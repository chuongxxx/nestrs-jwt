use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken, interfaces::NativeModule,
};
use nest_jwt::{
    JwtModule, JwtModuleOptions, JwtService, JwtServiceError, JwtSignOptions, JwtVerifyOptions,
};
use serde_json::{Value, json};
use std::sync::Arc;

struct Consumer(Arc<JwtService>);

#[Injectable]
impl Consumer {
    fn new(jwt: Arc<JwtService>) -> Self {
        Self(jwt)
    }
}

#[Module(imports = [JwtModule], providers = [Consumer])]
#[derive(Default)]
struct BareImport;

#[Module(imports = [JwtModule::register(JwtModuleOptions {
    secret: Some("configured-test-key".into()), ..Default::default()
})], providers = [Consumer])]
#[derive(Default)]
struct ConfiguredImport;

async fn resolve_consumer<M: NativeModule>() -> Arc<Consumer> {
    let app =
        NestFactory::createApplicationContext(&M::definition(), NestFactoryOptions::default())
            .await
            .unwrap();
    let service = app
        .get(&InjectionToken::of::<Consumer>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Consumer>()
        .unwrap();
    app.close(None).await.unwrap();
    service
}

#[tokio::test]
async fn bare_jwt_import_exports_service_without_installing_a_default_key() {
    let jwt = &resolve_consumer::<BareImport>().await.0;
    assert!(matches!(
        jwt.sign(json!({"sub": "tester"}), None),
        Err(JwtServiceError::MissingSecret)
    ));
    let token = jwt
        .sign(
            json!({"sub": "tester"}),
            Some(JwtSignOptions {
                secret: Some("per-call-test-key".into()),
                ..Default::default()
            }),
        )
        .unwrap();
    let claims: Value = jwt
        .verify(
            &token,
            Some(JwtVerifyOptions {
                secret: Some("per-call-test-key".into()),
                ..Default::default()
            }),
        )
        .unwrap();
    assert_eq!(claims["sub"], "tester");
}

#[tokio::test]
async fn configured_jwt_import_still_exports_the_service_with_a_key() {
    let jwt = &resolve_consumer::<ConfiguredImport>().await.0;
    let token = jwt.sign(json!({"sub": "tester"}), None).unwrap();
    let claims: Value = jwt.verify(&token, None).unwrap();
    assert_eq!(claims["sub"], "tester");
}
