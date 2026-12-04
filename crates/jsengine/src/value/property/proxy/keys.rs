use super::Proxy;
use crate::{Addons, Engine, Error, Failure, Invocation, Value, value::Atom};
use std::collections::HashSet;

impl Proxy {
    pub(crate) fn keys(
        &self,
        engine: &mut Engine,
        host: &mut impl Addons,
    ) -> Result<Vec<Atom>, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "ownKeys", host)? else {
            return engine.listing(&self.target, host);
        };
        let object = engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone()],
            },
            host,
        )?;
        let values = engine.reflectargs(&object, host)?;
        let mut keys = Vec::with_capacity(values.len());
        let mut unique = HashSet::new();
        for value in values {
            let key = match value {
                Value::Text(text) => Atom::String(text),
                Value::Symbol(symbol) => Atom::Symbol(symbol),
                _ => return Err(engine.raise(Error::Type, "Proxy ownKeys requires property keys")),
            };
            if !unique.insert(key.clone()) {
                return Err(engine.raise(Error::Type, "Proxy ownKeys returned duplicate key"));
            }
            keys.push(key);
        }
        let extensible = engine.testing(&self.target, host)?;
        let target = engine.listing(&self.target, host)?;
        for key in &target {
            let property = engine.observing(&self.target, key, host)?;
            if (!extensible || property.is_some_and(|item| !item.configurable))
                && !unique.contains(key)
            {
                return Err(engine.raise(Error::Type, "Proxy ownKeys omitted target key"));
            }
        }
        if !extensible && target.len() != keys.len() {
            return Err(engine.raise(Error::Type, "Proxy ownKeys added key to fixed target"));
        }
        Ok(keys)
    }
}
