mod cargo;
mod change;
pub mod declarations;
mod model;
mod policy;
mod runner;

pub use change::{Change, Kind, Source, parse};
pub use model::{Cost, Domain, Gate, Plan};
pub use runner::command;

pub type Result<T> = std::result::Result<T, String>;

pub fn plan(root: &std::path::Path, source: &Source, full: bool) -> Result<Plan> {
    let changes = source.read(root)?;
    let graph = cargo::Graph::load(root)?;
    Ok(policy::build(changes, &graph, full))
}

pub fn execute(root: &std::path::Path, plan: &mut Plan) -> Result<()> {
    runner::execute(root, plan)
}
