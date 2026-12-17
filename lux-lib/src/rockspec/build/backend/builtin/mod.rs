use std::collections::HashMap;

use serde::Deserialize;

pub(crate) mod module_spec;
pub(crate) use module_spec::internal;
pub use module_spec::{Module, ModulePaths, ModuleSpec, ParseLuaModuleError};

#[derive(Debug, PartialEq, Deserialize, Default, Clone)]
pub struct Builtin {
    /// Keys are module names in the format normally used by the `require()` function
    pub modules: HashMap<Module, ModuleSpec>,
}
