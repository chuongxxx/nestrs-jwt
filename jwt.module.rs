use crate::{JwtModuleOptions, JwtService};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        ModuleDefinition, ModuleMetadata, NativeModule, NativeProvider,
    },
};
use std::sync::Arc;

#[derive(Default)]
pub struct JwtModule;

impl JwtModule {
    pub fn register(options: JwtModuleOptions) -> ModuleDefinition {
        let mut module = ModuleMetadata::new::<Self>("JwtModule");
        module.global = options.global;
        Self::with_service(&mut module, JwtService::new(options));
        ModuleDefinition::dynamic_module(module)
    }

    fn with_service(module: &mut ModuleMetadata, service: JwtService) {
        let token = InjectionToken::of::<JwtService>();
        module.providers.push(NativeProvider::value(
            token.clone(),
            "JwtService",
            Arc::new(service),
        ));
        module.exports.push(token);
    }
}

impl NativeModule for JwtModule {
    fn definition() -> ModuleDefinition {
        let mut module = ModuleMetadata::new::<Self>("JwtModule");
        Self::with_service(&mut module, JwtService::default());
        ModuleDefinition::static_module(module)
    }
}
