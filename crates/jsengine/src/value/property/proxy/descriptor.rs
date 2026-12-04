use super::{Proxy, access::atom};
use crate::{
    Addons, Content, Engine, Error, Failure, Invocation, Property, Value,
    value::{Atom, property::Descriptor},
};

impl Proxy {
    pub(crate) fn observe(
        &self,
        engine: &mut Engine,
        key: &Atom,
        host: &mut impl Addons,
    ) -> Result<Option<Property>, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "getOwnPropertyDescriptor", host)? else {
            return engine.observing(&self.target, key, host);
        };
        let result = engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone(), atom(key)],
            },
            host,
        )?;
        if result != Value::Undefined && !matches!(result, Value::Object(_)) {
            return Err(engine.raise(Error::Type, "Proxy descriptor trap must return an object"));
        }
        let target = engine.observing(&self.target, key, host)?;
        if result == Value::Undefined {
            if let Some(property) = target
                && (!property.configurable || !engine.testing(&self.target, host)?)
            {
                return Err(engine.raise(Error::Type, "Proxy descriptor concealed target property"));
            }
            return Ok(None);
        }
        let extensible = engine.testing(&self.target, host)?;
        let property = engine.parsing(&result, host)?.complete(None);
        if target.is_none() && !extensible {
            return Err(engine.raise(Error::Type, "Proxy descriptor added to fixed target"));
        }
        if let Some(old) = &target
            && !old.compatible(&property)
        {
            return Err(engine.raise(Error::Type, "Proxy descriptor is incompatible"));
        }
        if !property.configurable {
            let Some(old) = target else {
                return Err(engine.raise(Error::Type, "Proxy descriptor invented fixed property"));
            };
            if old.configurable
                || matches!(
                    (&property.content, &old.content),
                    (
                        Content::Data {
                            writable: false,
                            ..
                        },
                        Content::Data { writable: true, .. }
                    )
                )
            {
                return Err(engine.raise(Error::Type, "Proxy descriptor violated fixed property"));
            }
        }
        Ok(Some(property))
    }

    pub(crate) fn define(
        &self,
        engine: &mut Engine,
        key: &Atom,
        descriptor: Descriptor,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "defineProperty", host)? else {
            return engine.specify(&self.target, key, descriptor, host);
        };
        let value = descriptor.clone().object(engine)?;
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone(), atom(key), value],
                },
                host,
            )?
            .truth();
        if !result {
            return Ok(false);
        }
        let target = engine.observing(&self.target, key, host)?;
        let extensible = engine.testing(&self.target, host)?;
        if target.is_none() && !extensible {
            return Err(engine.raise(Error::Type, "Proxy define added to fixed target"));
        }
        if descriptor.configurable == Some(false)
            && target.as_ref().is_none_or(|old| old.configurable)
        {
            return Err(engine.raise(Error::Type, "Proxy define invented fixed property"));
        }
        if let Some(old) = target {
            let next = descriptor.clone().complete(Some(old.clone()));
            let freezing = descriptor.writable == Some(false)
                && !old.configurable
                && old.writable() == Some(true);
            if !old.compatible(&next) || freezing {
                return Err(engine.raise(Error::Type, "Proxy define violated fixed property"));
            }
        }
        Ok(true)
    }
}
