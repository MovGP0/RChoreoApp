#[cfg(feature = "debug-otel")]
use std::env;

#[cfg(feature = "debug-otel")]
pub(crate) struct OTelGuard {
    provider: Option<opentelemetry_sdk::trace::SdkTracerProvider>,
    _runtime: Option<tokio::runtime::Runtime>,
}

#[cfg(not(feature = "debug-otel"))]
pub(crate) struct OTelGuard;

#[cfg(feature = "debug-otel")]
impl Drop for OTelGuard {
    fn drop(&mut self) {
        choreo_components::observability::set_tracing_enabled(false);
        if let Some(provider) = self.provider.take()
            && let Err(error) = provider.shutdown()
        {
            log::warn!("failed to shut down OTEL tracer provider: {error}");
        }
    }
}

#[cfg(feature = "debug-otel")]
pub(crate) fn init_debug_otel() -> OTelGuard {
    if !has_otlp_endpoint() {
        log::info!(
            "OTEL trace export disabled because no OTLP endpoint environment variable is set"
        );
        return OTelGuard {
            provider: None,
            _runtime: None,
        };
    }

    match build_tracer_provider() {
        Ok((provider, runtime)) => {
            opentelemetry::global::set_tracer_provider(provider.clone());
            choreo_components::observability::set_tracing_enabled(true);
            emit_startup_probe_span();
            log::info!(
                "OTEL trace export enabled for desktop debug build: service.name={}, protocol={}, endpoint={}",
                otel_service_name(),
                otlp_protocol().as_env_value(),
                otlp_endpoint_for_log()
            );
            OTelGuard {
                provider: Some(provider),
                _runtime: runtime,
            }
        }
        Err(error) => {
            choreo_components::observability::set_tracing_enabled(false);
            log::warn!("failed to initialize OTEL trace export: {error}");
            OTelGuard {
                provider: None,
                _runtime: None,
            }
        }
    }
}

#[cfg(not(feature = "debug-otel"))]
pub(crate) fn init_debug_otel() -> OTelGuard {
    OTelGuard
}

#[cfg(feature = "debug-otel")]
fn has_otlp_endpoint() -> bool {
    env::var_os("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT").is_some()
        || env::var_os("OTEL_EXPORTER_OTLP_ENDPOINT").is_some()
}

#[cfg(feature = "debug-otel")]
fn build_tracer_provider() -> Result<
    (
        opentelemetry_sdk::trace::SdkTracerProvider,
        Option<tokio::runtime::Runtime>,
    ),
    Box<dyn std::error::Error + Send + Sync>,
> {
    use opentelemetry_otlp::Protocol;
    use opentelemetry_otlp::WithExportConfig;
    use opentelemetry_sdk::Resource;

    let resource = Resource::builder_empty()
        .with_service_name(otel_service_name())
        .build();

    match otlp_protocol() {
        OtlpProtocol::Grpc => {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("rchoreo-otel")
                .build()?;
            let endpoint = otlp_grpc_endpoint();
            let provider = runtime.block_on(async move {
                let exporter = opentelemetry_otlp::SpanExporter::builder()
                    .with_tonic()
                    .with_endpoint(endpoint)
                    .build()?;

                Ok::<_, opentelemetry_otlp::ExporterBuildError>(
                    opentelemetry_sdk::trace::SdkTracerProvider::builder()
                        .with_batch_exporter(exporter)
                        .with_resource(resource)
                        .build(),
                )
            })?;

            Ok((provider, Some(runtime)))
        }
        OtlpProtocol::HttpProtobuf => {
            let exporter = opentelemetry_otlp::SpanExporter::builder()
                .with_http()
                .with_protocol(Protocol::HttpBinary)
                .build()?;

            Ok((
                opentelemetry_sdk::trace::SdkTracerProvider::builder()
                    .with_batch_exporter(exporter)
                    .with_resource(resource)
                    .build(),
                None,
            ))
        }
    }
}

#[cfg(feature = "debug-otel")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OtlpProtocol {
    Grpc,
    HttpProtobuf,
}

#[cfg(feature = "debug-otel")]
impl OtlpProtocol {
    const fn as_env_value(self) -> &'static str {
        match self {
            Self::Grpc => "grpc",
            Self::HttpProtobuf => "http/protobuf",
        }
    }
}

#[cfg(feature = "debug-otel")]
fn otlp_protocol() -> OtlpProtocol {
    let protocol = env::var("OTEL_EXPORTER_OTLP_TRACES_PROTOCOL")
        .or_else(|_| env::var("OTEL_EXPORTER_OTLP_PROTOCOL"))
        .unwrap_or_default()
        .to_ascii_lowercase();

    if protocol == "grpc"
        || env::var("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")
            .is_ok_and(|endpoint| is_grpc_endpoint(&endpoint))
        || env::var("OTEL_EXPORTER_OTLP_ENDPOINT").is_ok_and(|endpoint| is_grpc_endpoint(&endpoint))
    {
        OtlpProtocol::Grpc
    } else {
        OtlpProtocol::HttpProtobuf
    }
}

#[cfg(feature = "debug-otel")]
fn is_grpc_endpoint(endpoint: &str) -> bool {
    endpoint.contains(":4317")
}

#[cfg(feature = "debug-otel")]
fn otlp_grpc_endpoint() -> String {
    if let Ok(endpoint) = env::var("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")
        && is_non_empty(&endpoint)
        && !endpoint.ends_with("/v1/traces")
    {
        return endpoint;
    }

    env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
        .ok()
        .filter(|endpoint| is_non_empty(endpoint))
        .unwrap_or_else(|| "http://localhost:4317".to_string())
}

#[cfg(feature = "debug-otel")]
fn otel_service_name() -> String {
    env::var("OTEL_SERVICE_NAME")
        .ok()
        .filter(|value| is_non_empty(value))
        .unwrap_or_else(|| "rchoreo_desktop".to_string())
}

#[cfg(feature = "debug-otel")]
fn otlp_trace_endpoint() -> Option<String> {
    env::var("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT")
        .ok()
        .filter(|endpoint| is_non_empty(endpoint))
        .or_else(|| env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok())
        .filter(|endpoint| is_non_empty(endpoint))
}

#[cfg(feature = "debug-otel")]
fn otlp_endpoint_for_log() -> String {
    match otlp_protocol() {
        OtlpProtocol::Grpc => otlp_grpc_endpoint(),
        OtlpProtocol::HttpProtobuf => {
            otlp_trace_endpoint().unwrap_or_else(|| "<opentelemetry default>".to_string())
        }
    }
}

#[cfg(feature = "debug-otel")]
fn emit_startup_probe_span() {
    let mut span =
        choreo_components::observability::start_internal_span("choreo.desktop.otel_startup", None);
    span.set_string_attribute(
        "choreo.otel.protocol",
        otlp_protocol().as_env_value().to_string(),
    );
    span.set_string_attribute("choreo.otel.endpoint", otlp_endpoint_for_log());
}

#[cfg(feature = "debug-otel")]
fn is_non_empty(value: &str) -> bool {
    !value.trim().is_empty()
}

#[cfg(all(test, feature = "debug-otel"))]
mod tests {
    use super::is_grpc_endpoint;
    use super::is_non_empty;

    #[test]
    fn grpc_endpoint_detection_accepts_aspire_host_port() {
        assert!(is_grpc_endpoint("http://127.0.0.1:4317"));
    }

    #[test]
    fn grpc_endpoint_detection_rejects_http_trace_endpoint() {
        assert!(!is_grpc_endpoint("http://127.0.0.1:4318/v1/traces"));
    }

    #[test]
    fn empty_environment_value_is_not_configured() {
        assert!(!is_non_empty("   "));
    }
}
