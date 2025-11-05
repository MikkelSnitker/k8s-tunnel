use std::path::Path;

use kube::{config::{KubeConfigOptions, Kubeconfig}, Client, Config};


pub async fn build_client(
    kubeconfig_path: Option<&Path>,
    context: Option<&str>,
    namespace: Option<&str>,
) -> Result<Client, Box<dyn std::error::Error>> {
    // Options: context + (optional) explicit kubeconfig path
    let opts = KubeConfigOptions {
        context: context.map(str::to_owned),
        // cluster/user can also be set here if you want to target by names
        ..Default::default()
    };

    // Load config either from a specific file or the default chain
    let cfg = if let Some(path) = kubeconfig_path {
        // Read that file and use it as the only source
        let kc = Kubeconfig::read_from(path)?;
        Config::from_custom_kubeconfig(kc, &opts).await?
    } else {
        Config::from_kubeconfig(&opts).await? // respects $KUBECONFIG or ~/.kube/config
    };

    // Optional: override default namespace for this client session
    let cfg = if let Some(ns) = namespace {
        Config { default_namespace: ns.to_string(), ..cfg }
    } else { cfg };

    Ok(Client::try_from(cfg)?)
}