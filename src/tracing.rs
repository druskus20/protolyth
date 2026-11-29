pub fn setup_tracing(cli: &crate::cli::Args) {
    use tracing::level_filters::LevelFilter;
    use tracing_subscriber::{
        EnvFilter, Layer, Registry, layer::SubscriberExt, util::SubscriberInitExt,
    };

    let env_filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::ERROR.into())
        .from_env_lossy()
        .add_directive(
            format!("{}={}", env!("CARGO_PKG_NAME"), cli.log_level())
                .parse()
                .unwrap(),
        );

    let stdout_layer = {
        let layer = tracing_subscriber::fmt::layer()
            .with_ansi(true)
            .with_file(true)
            .with_line_number(true)
            .with_target(true)
            .without_time()
            //.with_timer(tracing_subscriber::fmt::time::uptime())
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::CLOSE);

        layer.with_filter(env_filter)
    };

    Registry::default()
        .with(stdout_layer)
        .with(tracing_error::ErrorLayer::default())
        .init();
}
