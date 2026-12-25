//! The MCP server: what an AI assistant connected to a user's account can do with their collection. `docs/mcp.md`
//! describes it, and its tools are in `tools`.
//!
//! The SDK reads the messages and writes the answers. It runs each tool call in a task of its own, outside the
//! application's context: no database, nobody to attribute the changes to. So its handler only passes the calls on, and
//! [`answer`] runs them here, in the request. A request that ends early then also ends its transaction.

mod reading;
mod refusals;
pub mod review;
mod shown;
mod tools;

use std::pin::pin;
use std::sync::Arc;

use laravel::prelude::*;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, JsonObject, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData, RoleServer, ServerHandler};
use tokio::sync::{mpsc, oneshot};
use url::Url;

use crate::actions::activity_log;
use crate::actions::assistant_authorizations::issuer;
use crate::app::NAME;
use crate::models::{Assistant, User};

pub use refusals::{Refused, explained, sentence};
pub use shown::Catalog;

/// A file of 8 MB in Base64 fits, with what goes around it, and the message stays under the limit that
/// `docs/deployment.md` gives to a reverse proxy.
pub const LARGEST_MESSAGE_MEGABYTES: usize = 12;

/// Who a message comes from.
pub struct Caller {
    pub user: User,
    pub assistant: Assistant,
}

/// Answer a message. Nothing is kept in memory for the next one: each has its token.
pub async fn answer(user: User, request: Request) -> laravel::Result<Response> {
    let Some(assistant) = request.extension::<Assistant>().cloned() else {
        return Err(laravel::abort(401));
    };
    let (calls, mut received) = mpsc::channel(1);
    let server = Server {
        can_write: assistant.can_write,
        calls,
    };
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(LARGEST_MESSAGE_MEGABYTES * 1024 * 1024)
        // The framework only answers under the application's own host. A browser's page has no token, and only
        // Omnia's own could send one.
        .disable_allowed_hosts()
        .enforce_origin_validation()
        .with_allowed_origins(own_origin());
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(NeverSessionManager::default()),
        config,
    );

    let name = assistant.name.clone();
    let caller = Caller { user, assistant };
    let mut answered = pin!(service.handle(request.into_http()));
    activity_log::through_assistant(&name, async {
        loop {
            tokio::select! {
                response = &mut answered => return Ok(response.into_response()),
                Some(Call { name, arguments, answer }) = received.recv() => {
                    // Nobody waits for it anymore when the assistant cancelled the call.
                    let _ = answer.send(tools::call(&caller, &name, arguments).await);
                }
            }
        }
    })
    .await
}

/// Omnia's own address with its port, without which the SDK allows every port of the host.
fn own_origin() -> Option<String> {
    let address = Url::parse(&issuer()).ok()?;

    Some(format!(
        "{}://{}:{}",
        address.scheme(),
        address.host_str()?,
        address.port_or_known_default()?
    ))
}

struct Call {
    name: String,
    arguments: JsonObject,
    answer: oneshot::Sender<CallToolResult>,
}

#[derive(Clone)]
struct Server {
    can_write: bool,
    calls: mpsc::Sender<Call>,
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(NAME, env!("CARGO_PKG_VERSION")))
            .with_instructions(tools::INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(tools::listed(self.can_write)))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        tools::listed(self.can_write).into_iter().find(|tool| tool.name == name)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let (answer, answered) = oneshot::channel();
        let call = Call {
            name: request.name.into_owned(),
            arguments: request.arguments.unwrap_or_default(),
            answer,
        };
        let gone = || ErrorData::internal_error("The request ended", None);
        self.calls.send(call).await.map_err(|_| gone())?;

        Ok(answered.await.map_err(|_| gone())?.into())
    }
}
