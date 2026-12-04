use super::{Engine, Flow, Host, Value};
use crate::Failure;
use crate::syntax::Protection;

impl Engine {
    pub(super) fn protection(
        &mut self,
        protection: &Protection,
        scope: usize,
        host: &mut impl Host,
    ) -> Result<Flow, Failure> {
        let child = self.scope(scope);
        let mut flow = self.block(&protection.body, child, host)?;
        if let Flow::Throw(value) = &flow
            && let Some(catch) = &protection.catch
        {
            let binding = self.scope(scope);
            if let Some(name) = &catch.name {
                self.define(
                    binding,
                    name.clone(),
                    value.thrown().expect("throw flow").clone(),
                    true,
                )?;
            }
            let child = self.scope(binding);
            flow = self.block(&catch.body, child, host)?;
        }
        if let Some(body) = &protection.finally {
            let child = self.scope(scope);
            let finalization = self.block(body, child, host)?;
            if !matches!(finalization, Flow::Next(_)) {
                flow = finalization;
            }
        }
        Ok(flow.fill(Some(Value::Undefined)))
    }
}
