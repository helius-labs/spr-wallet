//! Dart HTTP transport callback adapted into `SprClient<SolanaRpc>`.

use std::{collections::HashMap, fmt, future::Future, pin::Pin, sync::Arc, thread, time::Duration};

use flutter_rust_bridge::{frb, DartFnFuture};
use futures::executor::block_on;
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue, RETRY_AFTER},
    StatusCode,
};
use reqwest_middleware::{ClientBuilder, Middleware, Next};
use solana_commitment_config::CommitmentConfig;
use solana_rpc_client::{
    http_sender::HttpSender,
    rpc_client::{RpcClient, RpcClientConfig},
};
use spr_api::{
    ApiError, HttpClient, HttpFuture, HttpRequest, HttpResponse, SprApi, BLOCKING_REQUEST_TIMEOUT,
};
use spr_client::{
    prover::{
        tee::{SignedTeePolicy, TeeNetwork, WireVersion},
        AsyncProverClient,
    },
    ProofDataSource, SolanaRpc, SprClient, SprIndexer,
};

use crate::api::{
    error::{failed, WalletError},
    types::{
        ProverTeeNetwork, ProverWire, TransportFailure, TransportRequest, TransportResponse,
        WalletConfig,
    },
};

const RPC_TIMEOUT: Duration = Duration::from_secs(29);
const TIMEOUT_MARGIN: Duration = Duration::from_secs(1);

/// What a Dart transport answered. A Dart callback returns no typed error.
#[frb(non_opaque)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportOutcome {
    Response(TransportResponse),
    Failure(TransportFailure),
}

#[derive(Debug)]
struct FailureError(TransportFailure);

impl fmt::Display for FailureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.status {
            Some(status) => write!(
                f,
                "transport failed after status {status}: {}",
                self.0.message
            ),
            None => f.write_str(&self.0.message),
        }
    }
}

impl std::error::Error for FailureError {}

type Callback = Arc<dyn Fn(TransportRequest) -> DartFnFuture<TransportOutcome> + Send + Sync>;

/// Build a configured [`SprClient<SolanaRpc>`] sending all HTTP traffic through `send`.
pub(crate) fn build_client(
    config: &WalletConfig,
    send: impl Fn(TransportRequest) -> DartFnFuture<TransportOutcome> + Send + Sync + 'static,
) -> Result<SprClient<SolanaRpc>, WalletError> {
    let sender = Sender(Arc::new(send));
    let rpc = solana_rpc(config.rpc_url.clone(), sender.clone())?;
    let indexer = SprIndexer::with_api(
        SprApi::with_client(&config.indexer_url, sender.clone())
            .with_request_timeout(BLOCKING_REQUEST_TIMEOUT)
            .into_blocking(),
    );
    let wire = config.prover_wire.unwrap_or(ProverWire::V2);
    let prover = AsyncProverClient::with_client(config.prover_url.clone(), sender);
    let prover = match config.prover_tee_network {
        Some(network) => prover
            .with_tee(SignedTeePolicy::for_network(network.into()).only(wire.into()))
            .into_blocking(),
        None if prover.has_tee() => return Err(WalletError::ProverPolicyMissing),
        None => prover.into_blocking(),
    };
    let mut client =
        SprClient::new(rpc, indexer, prover).with_proof_data_source(ProofDataSource::Client);
    if let Some(fee) = config.priority_fee_lamports {
        client = client.with_priority_fee(fee);
    }
    Ok(client)
}

fn solana_rpc(url: String, sender: Sender) -> Result<SolanaRpc, WalletError> {
    let base = reqwest::Client::builder()
        .build()
        .map_err(|err| failed(err.to_string()))?;
    let client = ClientBuilder::new(base).with(sender).build();
    Ok(SolanaRpc::with_client(RpcClient::new_sender(
        HttpSender::new_with_client_with_middleware(url, client),
        RpcClientConfig::with_commitment(CommitmentConfig::confirmed()),
    )))
}

#[derive(Clone)]
struct Sender(Callback);

impl fmt::Debug for Sender {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DartTransportSender")
    }
}

/// A Dart answer not yet taken. When a request times out and its Rust future is
/// dropped before Dart answers, FRB panics on later callbacks if the Dart
/// answer arrives to a dropped receiver; drain dropped futures on a background
/// thread instead.
struct Awaited(Option<DartFnFuture<TransportOutcome>>);

impl Drop for Awaited {
    fn drop(&mut self) {
        if let Some(answer) = self.0.take() {
            let _ = thread::Builder::new()
                .name("spr-mobile-late-answer".into())
                .spawn(move || drop(block_on(answer)));
        }
    }
}

fn answered(
    answer: DartFnFuture<TransportOutcome>,
) -> Pin<Box<dyn Future<Output = Result<TransportResponse, TransportFailure>> + Send>> {
    let mut answer = Awaited(Some(answer));
    Box::pin(async move {
        let outcome = answer.0.as_mut().expect("held until it answers").await;
        answer.0.take();
        match outcome {
            TransportOutcome::Response(response) => Ok(response),
            TransportOutcome::Failure(failure) => Err(failure),
        }
    })
}

#[async_trait::async_trait]
impl Middleware for Sender {
    async fn handle(
        &self,
        request: reqwest::Request,
        _: &mut http::Extensions,
        _: Next<'_>,
    ) -> reqwest_middleware::Result<reqwest::Response> {
        let body = request
            .body()
            .and_then(reqwest::Body::as_bytes)
            .unwrap_or_default()
            .to_vec();
        let req = TransportRequest {
            method: request.method().to_string(),
            url: request.url().to_string(),
            headers: request_headers(request.headers()),
            body,
            max_response_bytes: None,
            timeout_ms: millis(RPC_TIMEOUT),
        };
        let limit = RPC_TIMEOUT + TIMEOUT_MARGIN;
        let response = tokio::time::timeout(limit, answered((self.0)(req)))
            .await
            .unwrap_or_else(|_| {
                Err(TransportFailure {
                    message: format!("no response within {} s", limit.as_secs()),
                    status: None,
                })
            })
            .map_err(|failure| reqwest_middleware::Error::middleware(FailureError(failure)))?;
        let mut builder = http::Response::builder().status(response.status);
        if let Some(headers) = builder.headers_mut() {
            *headers = response_headers(response.headers);
            headers.remove(RETRY_AFTER);
        }
        let response = builder
            .body(response.body)
            .map_err(reqwest_middleware::Error::middleware)?;
        Ok(response.into())
    }
}

impl HttpClient for Sender {
    fn send<'a>(&'a self, request: HttpRequest) -> HttpFuture<'a> {
        let callback = Arc::clone(&self.0);
        Box::pin(async move {
            let HttpRequest {
                method,
                url,
                headers,
                mut body,
                timeout,
                body_limit,
            } = request;
            let req = TransportRequest {
                method: method.to_string(),
                url,
                headers: request_headers(&headers),
                body: std::mem::take(&mut *body),
                max_response_bytes: body_limit
                    .map(|limit| u32::try_from(limit).unwrap_or(u32::MAX)),
                timeout_ms: millis(timeout.map_or(RPC_TIMEOUT, transport_deadline)),
            };
            let response = answered(callback(req)).await.map_err(|failure| {
                let lost = failure.status.is_some();
                let err = FailureError(failure);
                if lost {
                    ApiError::ResponseLost(Box::new(err))
                } else {
                    ApiError::HttpClient(Box::new(err))
                }
            })?;
            let status = StatusCode::from_u16(response.status)
                .map_err(|error| ApiError::HttpClient(Box::new(error)))?;
            Ok(HttpResponse {
                status,
                headers: response_headers(response.headers),
                body: response.body,
            })
        })
    }
}

impl From<ProverTeeNetwork> for TeeNetwork {
    fn from(network: ProverTeeNetwork) -> Self {
        match network {
            ProverTeeNetwork::Mainnet => Self::Mainnet,
            ProverTeeNetwork::Devnet => Self::Devnet,
        }
    }
}

impl From<ProverWire> for WireVersion {
    fn from(wire: ProverWire) -> Self {
        match wire {
            ProverWire::V1 => Self::V1,
            ProverWire::V2 => Self::V2,
        }
    }
}

fn transport_deadline(timeout: Duration) -> Duration {
    timeout.saturating_sub(TIMEOUT_MARGIN).max(timeout / 2)
}

fn millis(timeout: Duration) -> u32 {
    u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX)
}

fn request_headers(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .map(|(name, value)| {
            (
                name.to_string(),
                String::from_utf8_lossy(value.as_bytes()).into_owned(),
            )
        })
        .collect()
}

fn response_headers(headers: HashMap<String, String>) -> HeaderMap {
    headers
        .into_iter()
        .filter_map(|(name, value)| {
            Some((
                HeaderName::from_bytes(name.as_bytes()).ok()?,
                HeaderValue::from_str(&value).ok()?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use futures::channel::oneshot;

    use super::*;

    fn failure() -> TransportOutcome {
        TransportOutcome::Failure(TransportFailure {
            message: "late".into(),
            status: None,
        })
    }

    #[test]
    fn an_answer_reaches_the_wallet() {
        let answer = block_on(answered(Box::pin(async { failure() })));
        assert_eq!(
            answer.err().map(|failure| failure.message),
            Some("late".into())
        );
    }

    #[test]
    fn a_dropped_request_still_takes_its_answer() {
        let (answer, awaited) = oneshot::channel();
        drop(answered(Box::pin(async move {
            awaited.await.expect("an answer")
        })));
        assert!(answer.send(failure()).is_ok());
    }
}
