use alloy_transport::{RpcError, TransportErrorKind};
use eyre::Report;
use revm::context::DBErrorMarker;

/// Database error type for `revm` `Database` / `DatabaseRef` implementations
/// used with swap-path pool calculations.
///
/// Self-contained — it does not wrap `reth`'s `ProviderError`. The original
/// `cakevm/swap-path` tied this to a pinned `reth` revision; this fork drops
/// the `reth` git dependency so the crate builds against a current `revm`
/// (38). Consumers backing `DatabaseRef` with a reth provider can map their
/// own provider errors into `InternalEyre`.
#[derive(Debug, thiserror::Error)]
pub enum FluxDBError {
    #[error("header not found: {0}")]
    HeaderNotFound(String),
    #[error("unknown block or tx index")]
    UnknownBlockOrTxIndex,
    #[error(transparent)]
    InternalEyre(Report),
    #[error(transparent)]
    MiddlewareError(#[from] RpcError<TransportErrorKind>),
}

impl DBErrorMarker for FluxDBError {}

impl From<Report> for FluxDBError {
    fn from(error: Report) -> Self {
        Self::InternalEyre(error)
    }
}
