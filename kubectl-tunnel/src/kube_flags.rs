use std::path::PathBuf;

use clap::{Parser, Args, ValueEnum};

/// Embed this in your commands with `#[command(flatten)] kube: KubeFlags`
#[derive(Args, Debug, Clone)]
 pub struct KubeFlags {
    /// Namespace to use
    #[arg(short = 'n', long)]
    pub namespace: Option<String>,

    /// If present, list across all namespaces
    #[arg(short = 'A', long, conflicts_with = "namespace")]
    pub all_namespaces: bool,

    /// Kubeconfig file path (defaults to KUBECONFIG or ~/.kube/config)
    #[arg(long, env = "KUBECONFIG")]
    pub kubeconfig: Option<PathBuf>,

    /// kubeconfig context to use
    #[arg(long)]
    pub context: Option<String>,

    /// API server address (overrides kubeconfig)
    #[arg(long)]
    pub server: Option<String>,

    /// Bearer token for authentication (overrides kubeconfig)
    #[arg(long)]
    pub token: Option<String>,

    /// Username for basic auth
    #[arg(long)]
    pub username: Option<String>,

    /// Password for basic auth
    #[arg(long)]
    pub password: Option<String>,

    /// Impersonate the user
    #[arg(long = "as")]
    pub as_user: Option<String>,

    /// Impersonate the group (repeatable)
    #[arg(long = "as-group")]
    pub as_group: Vec<String>,

    /// Cluster name in kubeconfig
    #[arg(long)]
    pub cluster: Option<String>,

    /// User name in kubeconfig
    #[arg(long)]
    pub user: Option<String>,

    /// Skip TLS verification
    #[arg(long)]
    pub insecure_skip_tls_verify: bool,

    /// TLS server name
    #[arg(long)]
    pub tls_server_name: Option<String>,

    /// CA, client cert, and key
    #[arg(long = "certificate-authority")]
    pub certificate_authority: Option<PathBuf>,
    #[arg(long = "client-certificate")]
    pub client_certificate: Option<PathBuf>,
    #[arg(long = "client-key")]
    pub client_key: Option<PathBuf>,

    /// Label selector (e.g. app=nginx)
    #[arg(short = 'l', long = "selector")]
    pub selector: Option<String>,

    /// Field selector
    #[arg(long = "field-selector")]
    pub field_selector: Option<String>,

    /// Output format (json|yaml|name|wide) — use template/jsonpath flags for advanced
    #[arg(short = 'o', long = "output", value_enum)]
    pub output: Option<Output>,

    /// Go template string/file
    #[arg(long = "template")]
    pub template: Option<String>,
    #[arg(long = "template-file")]
    pub template_file: Option<PathBuf>,

    /// JSONPath string/file
    #[arg(long = "jsonpath")]
    pub jsonpath: Option<String>,
    #[arg(long = "jsonpath-file")]
    pub jsonpath_file: Option<PathBuf>,

    /// Custom columns string/file
    #[arg(long = "custom-columns")]
    pub custom_columns: Option<String>,
    #[arg(long = "custom-columns-file")]
    pub custom_columns_file: Option<PathBuf>,

    /// Sort result by field (server-side)
    #[arg(long = "sort-by")]
    pub sort_by: Option<String>,

    /// Request timeout (e.g. 0, 30s, 1m)
    #[arg(long = "request-timeout")]
    pub request_timeout: Option<String>,

    /// Watch / watch-only (where it makes sense)
    #[arg(long)]
    pub watch: bool,
    #[arg(long = "watch-only", conflicts_with = "watch")]
    pub watch_only: bool,

    /// Pagination tuning
    #[arg(long = "chunk-size")]
    pub chunk_size: Option<u32>,
    #[arg(long = "limit-bytes")]
    pub limit_bytes: Option<u32>,

    /// Table rendering tweaks (kubectl-style)
    #[arg(long = "no-headers")]
    pub no_headers: bool,
    #[arg(long = "show-labels")]
    pub show_labels: bool,

    /// Server-side apply bits often expected on write ops
    #[arg(long = "server-side")]
    pub server_side: bool,
    #[arg(long = "field-manager")]
    pub field_manager: Option<String>,
    #[arg(long = "force-conflicts")]
    pub force_conflicts: bool,

    /// Validate manifests (true|false|strict|warn). Keep as free string for compatibility.
    #[arg(long = "validate")]
    pub validate: Option<String>,

    /// Dry-run strategy: client|server|none
    #[arg(long = "dry-run", value_enum)]
    pub dry_run: Option<DryRun>,

    /// Verbosity (same shape as kubectl's --v=N)
    #[arg(long = "v")]
    pub verbosity: Option<u8>,
}

#[derive(Clone, Debug, ValueEnum)]
pub enum Output { Json, Yaml, Name, Wide }

#[derive(Clone, Debug, ValueEnum)]
pub enum DryRun { Client, Server, None }