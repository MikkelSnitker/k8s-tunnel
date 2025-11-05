use std::{os::unix::process::CommandExt, path::Path, sync::Arc, time::Duration};

use futures::{pin_mut, prelude::*};
use k8s_openapi::api::core::v1::{
    Container, ContainerPort, HostPathVolumeSource, Pod, PodSpec, SecurityContext, Volume,
    VolumeMount,
};

mod kube_flags;
mod kube_client;
/* 
use kube::{
    Api, Client, ResourceExt,
    api::{AttachParams, ListParams, ObjectMeta, PartialObjectMeta, PatchParams, PostParams},
    runtime::{reflector::Lookup, watcher},
};*/

use kube::{runtime::reflector::Lookup, Api, Client, ResourceExt};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    stream,
};
/*
async fn create_pod(api: &Api<Pod>, name: String) -> kube::Result<Pod> {
    api.create(
        &PostParams {
            dry_run: true.into(),
            ..Default::default()
        },
        &Pod {
            metadata: ObjectMeta {
                name: name.clone().into(),
                ..Default::default()
            },
            spec: Some(PodSpec {
                volumes: vec![Volume {
                    name: "tunnel".into(),
                    host_path: HostPathVolumeSource {
                        type_: String::from("Directory").into(),
                        path: "/tunnel".into(),
                    }
                    .into(),

                    ..Default::default()
                }]
                .into(),
                containers: vec![Container {
                    name,
                    image: String::from("nginx").into(),
                    security_context: Some(SecurityContext {
                        privileged: true.into(),
                        ..Default::default()
                    }),
                    ports: vec![ContainerPort {
                        container_port: 80,
                        ..Default::default()
                    }]
                    .into(),
                    volume_mounts: vec![VolumeMount {
                        mount_path: "/tunnel".into(),
                        name: "tunnel".into(),
                        ..Default::default()
                    }]
                    .into(),
                    ..Default::default()
                }],
                ..Default::default()
            }),
            status: None,
        },
    )
    .await
}
 */
fn load_template(file: impl AsRef<Path>) -> Result<Pod, Box<dyn std::error::Error>> {
    let file = std::fs::File::open(file)?;
    let pod: Pod = serde_yaml::from_reader(file)?;

    Ok(pod)
}

use clap::{Parser, Subcommand};
use tun::AbstractDevice;

#[derive(Parser, Debug)]
#[command(name = "kubectl-tunnel")]
#[command(about = "Your kubectl extension", long_about = None)]
struct Cli {
    #[command(flatten)]
    pub kube: kube_flags::KubeFlags,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Another subcommand
    Connect {
        /// Required file path
       // #[arg(short, long)]
        tunnel: Option<String>,
    },
}
/*
async fn wait_for_pod(api: &Api<Pod>, pod: &Pod) -> Result<(), Box<dyn std::error::Error>> {
    let w = watcher(
        api.clone(),
        watcher::Config::default().fields(&format!("metadata.name={}", pod.name_any())),
    );
    let mut stream = w.boxed();

    while let Some(event) = stream.try_next().await? {
        match event {
            watcher::Event::Apply(pod) => {
                println!(
                    "Apply pod {} {}",
                    pod.name().map_or("".to_owned(), |name| name.into_owned()),
                    is_pod_ready(&pod)
                );
                if is_pod_ready(&pod) {
                    return Ok(());
                }
            }
            watcher::Event::Delete(pod) => {
                println!(
                    "Delete pod {} {}",
                    pod.name().map_or("".to_owned(), |name| name.into_owned()),
                    is_pod_ready(&pod)
                );
                if is_pod_ready(&pod) {
                    return Ok(());
                }
            }
            watcher::Event::InitApply(pod) => {
                println!(
                    "InitApply pod {} {}",
                    pod.name().map_or("".to_owned(), |name| name.into_owned()),
                    is_pod_ready(&pod)
                );
                if is_pod_ready(&pod) {
                    return Ok(());
                }
            }

            _ => println!("OTHER"),
        }
    }

    Ok(())
}


*/
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    println!("{:?}", args);
    let client = kube_client::build_client(args.kube.kubeconfig.as_deref(), args.kube.context.as_deref(), args.kube.namespace.as_deref()).await?;
    

    let api = match &args.kube.namespace {
        Some(ns) => Api::namespaced(client, ns.as_str()),
        None => Api::<Pod>::default_namespaced(client),
    };

    /*

    let pod = load_template("./template.yaml")?;
    let name = &pod.name().unwrap();
    let patch = kube::api::Patch::Apply(&pod);

    let pod = api
        .patch(
            &name.to_string().as_str(),
            &PatchParams::apply("tunnel-manager"),
            &patch,
        )
        .await?;
    println!("{:?}", args.namespace);

    let mut config = tun::Configuration::default();
    config
        .address("11.0.0.2")
        .netmask((255, 255, 255, 0))
        .destination("11.0.0.1")
        .mtu(1400)
        .platform_config(|config| {
            config.packet_information(true);
        })
        .up();

    //route add 10.0.0.0/8 10.0.0.2

    let dev = tun::create_as_async(&config).expect("Error creating TUN interface");

    //sudo route add -net <DEST_NET> -interface <INTERFACE_NAME>

    let p = std::process::Command::new("route")
        .args(vec![
            "add",
            "-net",
            "10.0.0.0/8",
            "-interface",
            dev.tun_name()?.as_str(),
        ])
        .status();
    println!("ROUTE ADD {:?}", p);

    wait_for_pod(&api, &pod).await?;

    let mut port = api.portforward(&name, &[80]).await?;
    let mut port =  port.take_stream(80)
            .expect("Port 80 should be exposed by the pod");   
    let _ = port.write(&format!("CONNECT 1231").as_bytes()).await;
    
//   lib::pipe(dev,port).await?;
*/
    match args.command {
        Commands::Connect { tunnel } => {
            if let Some(tunnel) = tunnel {
                let pod = api.get(&tunnel).await?;
                let mut ports = api.portforward(&pod.name_any(), &[80]).await?;
                if let Some(port) = ports.take_stream(80) {
                    
                    tokio::spawn(async {
                        
                    });
                }
            }

        },
    }
    
    Ok(())
}

fn is_pod_ready(pod: &Pod) -> bool {
    pod.status
        .as_ref()
        .and_then(|s| s.conditions.as_ref())
        .and_then(|conds| {
            conds
                .iter()
                .find(|c| c.type_ == "Ready" && c.status == "True")
        })
        .is_some()
}
