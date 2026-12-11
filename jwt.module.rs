use crate::{JwtModuleOptions, JwtService};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
};
use std::sync::Arc;

#[derive(Default)]
pub struct JwtModule;

impl JwtModule {
    pub fn register(options: JwtModuleOptions) -> ModuleDefinition {
        let mut module = ModuleMetadata::new::<Self>("JwtModule");
        module.global = options.global;
        let token = InjectionToken::of::<JwtService>();
        module.providers.push(NativeProvider::value(
            token.clone(),
            "JwtService",
            Arc::new(JwtService::new(options)),
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }
}
