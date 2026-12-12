use std::future::Future;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use futures::FutureExt as _;
use tracing::Instrument as _;
use warpui::r#async::executor::Background;

use crate::ai::ambient_agents::AmbientAgentTaskId;
use crate::server::server_api::ai::{AIClient, AgentRunClientEventRequest};

#[derive(Clone)]
pub(crate) struct SetupClientEventReporter {
    run_id: Option<AmbientAgentTaskId>,
    ai_client: Arc<dyn AIClient>,
    background: Arc<Background>,
}

impl SetupClientEventReporter {
    /// Constructs a reporter for setup paths that are intentionally not backed by an Oz run.
    pub(crate) fn noop(ai_client: Arc<dyn AIClient>, background: Arc<Background>) -> Self {
        Self {
            run_id: None,
            ai_client,
            background,
        }
    }

    pub(crate) async fn record_result<T, E: std::error::Error>(
        &self,
        step: SetupStep,
        future: impl Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let (step_name, span) = step.to_event_name_and_span();

        let start_timestamp = Utc::now();
        let result = future
            .map(|result| {
                result.inspect_err(|err| {
                    tracing::error!(error = %err);
                })
            })
            .instrument(span)
            .await;
        let finish_timestamp = Utc::now();

        self.post_setup_metric_event_best_effort(
            step_name,
            start_timestamp,
            finish_timestamp,
            result.is_err(),
        );
        result
    }

    pub(crate) fn record_value_detached<T>(
        &self,
        step: SetupStep,
        future: impl Future<Output = T> + Send + 'static,
    ) where
        T: Send + 'static,
    {
        let (step_name, span) = step.to_event_name_and_span();

        let reporter = self.clone();
        self.background
            .spawn(async move {
                let start_timestamp = Utc::now();
                future.instrument(span).await;
                let finish_timestamp = Utc::now();
                reporter.post_setup_metric_event_best_effort(
                    step_name,
                    start_timestamp,
                    finish_timestamp,
                    false,
                );
            })
            .detach();
    }

    fn post_setup_metric_event_best_effort(
        &self,
        event_name: &'static str,
        start_timestamp: DateTime<Utc>,
        finish_timestamp: DateTime<Utc>,
        is_error: bool,
    ) {
        let Some(run_id) = self.run_id else {
            return;
        };

        let ai_client = self.ai_client.clone();
        self.background
            .spawn(async move {
                let request = AgentRunClientEventRequest::setup_metric_event(
                    event_name,
                    start_timestamp,
                    finish_timestamp,
                    is_error,
                );
                Self::post_client_event(run_id, ai_client, event_name, request).await;
            })
            .detach();
    }

    async fn post_client_event(
        run_id: AmbientAgentTaskId,
        ai_client: Arc<dyn AIClient>,
        event_name: &'static str,
        request: AgentRunClientEventRequest,
    ) {
        tracing::info!(event_name, tags.cloud_agent = true);

        if let Err(err) = ai_client
            .post_agent_run_client_event(&run_id, request)
            .await
        {
            log::warn!("Failed to post setup client event {event_name} for run {run_id}: {err:#}");
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SetupStep {
    EnvironmentRepoClone,
    CacheSetup,
    EnvironmentSetupCommands,
    EnvironmentCodebaseIndexing,
}

macro_rules! span_and_name {
    ($name:literal) => {
        ($name, tracing::info_span!($name, tags.cloud_agent = true))
    };
}

impl SetupStep {
    fn to_event_name_and_span(self) -> (&'static str, tracing::Span) {
        match self {
            Self::EnvironmentRepoClone => {
                span_and_name!("setup_environment_repo_clone")
            }
            Self::CacheSetup => {
                span_and_name!("setup_caches")
            }
            Self::EnvironmentSetupCommands => {
                span_and_name!("setup_environment_setup_commands")
            }
            Self::EnvironmentCodebaseIndexing => {
                span_and_name!("setup_environment_codebase_indexing")
            }
        }
    }
}
