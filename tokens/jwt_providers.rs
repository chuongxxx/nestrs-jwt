//! Port map for upstream `lib/jwt.providers.ts`.

use crate::tokens::interfaces::JwtModuleOptions;
use crate::tokens::jwt_constants::JWT_MODULE_OPTIONS;
use crate::tokens::jwt_module::Provider;

pub fn createJwtProvider(options: JwtModuleOptions) -> Vec<Provider> {
    vec![Provider::value(JWT_MODULE_OPTIONS, options)]
}
