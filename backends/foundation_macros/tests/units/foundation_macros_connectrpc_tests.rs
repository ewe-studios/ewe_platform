#![expect(
    dead_code,
    reason = "The test checks registration and client generation"
)]

use foundation_connectrpc::{generate, service, Router};

#[service(package = "examples.scenario.v1")]
pub trait ScenarioService {
    async fn echo(
        &self,
        _ctx: foundation_connectrpc::RpcCtx,
        _request: foundation_connectrpc::Request<String>,
    ) -> foundation_connectrpc::ConnectResult<foundation_connectrpc::Response<String>>;
}

generate!(scenario_service_rpc_definitions => mod generated {
    server,
    client
});

#[test]
fn generates_the_service_server_and_client_from_the_descriptor() {
    assert_eq!(generated::SCENARIOSERVICE_NAME, SCENARIOSERVICE_NAME);
    assert_eq!(generated::procedure::ECHO, procedure::ECHO);

    let mut router = Router::new();
    generated::register_scenario_service(
        &mut router,
        std::sync::Arc::new(generated::UnimplementedScenarioServiceHandler),
    );
    assert!(std::mem::size_of::<generated::ScenarioServiceClient>() > 0);
}
