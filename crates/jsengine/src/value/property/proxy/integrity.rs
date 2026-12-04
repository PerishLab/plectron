use super::Proxy;
use crate::{Addons, Engine, Error, Failure, Invocation, Value};

impl Proxy {
    pub(crate) fn extensible(
        &self,
        engine: &mut Engine,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "isExtensible", host)? else {
            return engine.testing(&self.target, host);
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone()],
                },
                host,
            )?
            .truth();
        if result != engine.testing(&self.target, host)? {
            return Err(engine.raise(Error::Type, "Proxy extensibility disagrees with target"));
        }
        Ok(result)
    }

    pub(crate) fn prevent(
        &self,
        engine: &mut Engine,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "preventExtensions", host)? else {
            return engine.preventing(&self.target, host);
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone()],
                },
                host,
            )?
            .truth();
        if result && engine.testing(&self.target, host)? {
            return Err(engine.raise(Error::Type, "Proxy prevented an extensible target"));
        }
        Ok(result)
    }

    pub(crate) fn prototype(
        &self,
        engine: &mut Engine,
        host: &mut impl Addons,
    ) -> Result<Value, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "getPrototypeOf", host)? else {
            return engine.parenting(&self.target, host);
        };
        let result = engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone()],
            },
            host,
        )?;
        engine.validate(&result)?;
        if !matches!(result, Value::Object(_) | Value::Null) {
            return Err(engine.raise(Error::Type, "Proxy prototype must be an object or null"));
        }
        if !engine.testing(&self.target, host)? && result != engine.parenting(&self.target, host)? {
            return Err(engine.raise(Error::Type, "Proxy prototype disagrees with fixed target"));
        }
        Ok(result)
    }

    pub(crate) fn rebase(
        &self,
        engine: &mut Engine,
        parent: &Value,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        engine.validate(parent)?;
        if !matches!(parent, Value::Object(_) | Value::Null) {
            return Err(engine.raise(Error::Type, "prototype must be an object or null"));
        }
        let Some((delegate, trap)) = self.trap(engine, "setPrototypeOf", host)? else {
            return engine.rebasing(&self.target, parent, host);
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone(), parent.clone()],
                },
                host,
            )?
            .truth();
        if result
            && !engine.testing(&self.target, host)?
            && *parent != engine.parenting(&self.target, host)?
        {
            return Err(engine.raise(Error::Type, "Proxy rebase disagrees with fixed target"));
        }
        Ok(result)
    }
}
