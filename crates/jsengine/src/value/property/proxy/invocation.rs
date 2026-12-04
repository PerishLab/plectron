use super::Proxy;
use crate::{Addons, Engine, Error, Failure, Invocation, Value};

impl Proxy {
    pub(crate) fn apply(
        &self,
        engine: &mut Engine,
        invocation: Invocation,
        host: &mut impl Addons,
    ) -> Result<Value, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "apply", host)? else {
            return engine.apply(self.target.clone(), invocation, host);
        };
        let arguments = engine.array(invocation.arguments.into_iter().map(Some).collect())?;
        engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone(), invocation.receiver, arguments],
            },
            host,
        )
    }

    pub(crate) fn construct(
        &self,
        engine: &mut Engine,
        target: Value,
        arguments: Vec<Value>,
        host: &mut impl Addons,
    ) -> Result<Value, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "construct", host)? else {
            return engine.instantiate(self.target.clone(), target, arguments, host);
        };
        let values = engine.array(arguments.into_iter().map(Some).collect())?;
        let result = engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone(), values, target],
            },
            host,
        )?;
        if !matches!(result, Value::Object(_)) {
            return Err(engine.raise(Error::Type, "Proxy construct must return an object"));
        }
        Ok(result)
    }
}
