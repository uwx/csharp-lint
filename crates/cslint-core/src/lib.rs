//! C# lint engine.
pub mod lint;
pub use cslint_project as project;
pub use cslint_project::dotsettings;
pub use cslint_semantic as semantic;
pub use cslint_syntax as syntax;
pub mod workspace;
