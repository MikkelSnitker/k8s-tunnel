use std::{sync::Arc, time::Duration};

use clap::Parser;
use k8s_openapi::api::core::v1::{PodSpec, PodTemplateSpec, SecurityContext};
use kube::{api::{Patch, PatchParams}, runtime::{controller::Action, finalizer::{finalizer, Event}, Controller}, Api, Client, Resource, ResourceExt};
use lib::{crd::Tunnel};
use tracing::{info, warn};
use futures::StreamExt; 

#[derive(clap::Parser, Debug)]
#[command(name = "tunnel-controller", version, about = "VPN tunnel controller")]
struct Cli {
    /// Print the CRD YAML to stdout and exit
    #[arg(long)]
    print_crd: bool,
}

#[derive(Clone)] struct Ctx {
    client: Client,
}

#[derive(thiserror::Error, Debug)]
enum Error { 
    #[error(transparent)] 
    Kube(#[from] kube::Error), 
    
    #[error(transparent)] 
    Anyhow(#[from] anyhow::Error)
}

type Result<T, E = Error> = std::result::Result<T, E>;


#[tokio::main]
async fn main() -> Result<()> {
    
    let args = Cli::parse();
    if args.print_crd {
        let crd = lib::crd::crd();
        println!("{}", serde_yaml::to_string(&crd).expect("Print crd"));
        return Ok(());
    }

    println!("START! {:?}", args);
    let client = Client::try_default().await?;
    let tunnels: Api<lib::crd::Tunnel> = Api::all(client.clone());

    
    Controller::new(tunnels.clone(), Default::default())
        .run(reconcile, error_policy, Arc::new(Ctx {
            client
        }))
        .for_each(|res| async move {
            if let Err(err) = res { warn!(?err, "reconcile failed"); }
        })
        .await;
    Ok(())
}


async fn reconcile(tunnel: Arc<Tunnel>, ctx: Arc<Ctx>) -> Result<Action> {
    let client = Client::try_default().await?;
    let ns = tunnel.namespace().unwrap();
    let api: Api<Tunnel> = Api::namespaced(client, &ns);
    println!("RECONCILE");

    let finalizer_name = format!("{}.{}/finalizer", Tunnel::kind(&()), Tunnel::group(&())).to_lowercase();

    match finalizer(&api, &finalizer_name, tunnel, |event| async {
        match event {
            Event::Apply(t) => {
                apply(t, &ctx).await?;
                Ok::<_,Error>(Action::requeue(Duration::from_secs(5)))
            }
            Event::Cleanup(t) => {
                cleanup(t, &api).await?;
                Ok(Action::await_change())
            }
        }
   }).await {
    Ok(action) => Ok::<_,Error>(action),
    Err(err) => Err(Error::Anyhow( err.into())),
   }
}


type TunnelRef = std::sync::Arc<lib::crd::Tunnel>;
async fn apply(tunnel: TunnelRef, ctx: &Ctx) -> Result<()> {
    
    let spec: &lib::crd::TunnelSpec = &tunnel.spec;
    
    let name: &String = &tunnel.name_any();
    let mut container = spec.container.clone();
    let volumes = spec.volumes.clone();

    let ns = tunnel.namespace().unwrap();
    let api: Api<k8s_openapi::api::core::v1::Pod> = Api::namespaced(ctx.client.clone(), &ns);
    println!("PATCH POD...");
    
    let manager =  format!("{}-operator", &tunnel.controller_owner_ref(&()).map(|x|x.kind.to_ascii_lowercase()).unwrap_or_default());
    container.security_context = Some(SecurityContext {
        privileged: Some(true),
        ..SecurityContext::default()
    });

    let pod_template = PodTemplateSpec {
        spec: Some(PodSpec {
            containers: vec![container],
            volumes,
            .. Default::default()
        }),
        ..Default::default()
    };

    let mut metadata = pod_template.metadata.clone().unwrap_or_default();
    let label_name = format!("{}.{}/name", Tunnel::kind(&()), Tunnel::group(&())).to_lowercase();

    metadata.name = Some(name.clone());
    metadata.namespace = Some(ns);
    metadata.owner_references = Some(vec![tunnel.controller_owner_ref(&()).expect("CR has no UID yet")]);
    metadata.labels = Some(std::collections::BTreeMap::from([
                (String::from("app"), "tunnel".into()),
                (label_name, name.clone()),
            ]));
    let pod = k8s_openapi::api::core::v1::Pod {
        metadata,
        spec: pod_template.spec.clone(),
        .. Default::default()
    };

    if let Err(err) = api.patch(name, &PatchParams::apply(&manager), &Patch::Apply(pod) ).await {
        eprintln!("Error: {}", err);
        return  Err(err.into());
    }
    println!("POD PATCHED...");

    Ok(())
}

async fn cleanup(h: Arc<Tunnel>, _api: &Api<Tunnel>) -> Result<()> {
    info!(name=%h.name_any(), "cleanup before finalizer removal");
    // do any external teardown here (none for hello-world)
    Ok(())
}

fn error_policy(_obj: Arc<Tunnel>, _err: &Error, _ctx: Arc<Ctx>) -> Action {
    Action::requeue(std::time::Duration::from_secs(10))
}