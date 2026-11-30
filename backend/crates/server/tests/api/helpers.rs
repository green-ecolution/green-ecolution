use testkit::test_module::TestModule;
use testkit::{TestApp, TestAppBuilder, auth::AuthHarness, disabled_auth_settings};

fn test_module() -> Vec<Box<dyn server::module::Module>> {
    vec![Box::new(TestModule::new(Default::default()))]
}

pub async fn spawn_app() -> TestApp {
    TestAppBuilder::new(test_module()).spawn().await
}

pub async fn spawn_bare() -> TestApp {
    TestAppBuilder::new(vec![]).spawn().await
}

pub async fn spawn_with_auth() -> (AuthHarness, TestApp) {
    testkit::auth::spawn_with_auth(test_module()).await
}

pub async fn spawn_app_with_plugins() -> TestApp {
    TestAppBuilder::new(test_module())
        .auth(disabled_auth_settings())
        .plugins()
        .spawn()
        .await
}
