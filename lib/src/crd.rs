use k8s_openapi::{apiextensions_apiserver::pkg::apis::apiextensions::v1::CustomResourceDefinition, schemars::JsonSchema};
use serde::{Deserialize, Serialize};
use kube::core::CustomResourceExt; 
#[derive(kube::CustomResource, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[kube(
    group = "example.mikkel.dev",
    version = "v1",
    kind = "Tunnel",
    plural = "tunnels",
    status = "TunnelStatus",
    namespaced
)]
pub struct TunnelSpec {
    pub container: k8s_openapi::api::core::v1::Container, //k8s_openapi::api::core::v1::PodTemplateSpec,
    pub volumes: Option<Vec<k8s_openapi::api::core::v1::Volume>>,
    pub overlay_network: String,
    pub networks: Vec<String>,
    pub dns: Vec<DnsSpec>
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, JsonSchema)]
pub struct TunnelStatus {
}


#[derive(Serialize, Deserialize, Clone, Debug, Default, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DnsSpec {
    search: String,
    name_server: String
}



pub fn crd() -> CustomResourceDefinition {
       Tunnel::crd()
}