use super::Proxy;
use crate::value::property::define::same;
use crate::{
    Access, Addons, Content, Engine, Error, Failure, Invocation, Value,
    value::{Atom, View},
};

pub(super) fn atom(key: &Atom) -> Value {
    match key {
        Atom::String(value) => Value::Text(value.clone()),
        Atom::Symbol(value) => Value::Symbol(*value),
    }
}

impl Proxy {
    pub(super) fn trap(
        &self,
        engine: &mut Engine,
        name: &str,
        host: &mut impl Addons,
    ) -> Result<Option<(Value, Value)>, Failure> {
        let Some(delegate) = &self.delegate else {
            return Err(engine.raise(Error::Type, "Proxy has been revoked"));
        };
        let method = engine.read(&Access::direct(delegate, name), host)?;
        if matches!(method, Value::Undefined | Value::Null) {
            return Ok(None);
        }
        if engine.callable(&method).is_err() {
            return Err(engine.raise(Error::Type, "Proxy trap is not callable"));
        }
        Ok(Some((delegate.clone(), method)))
    }

    pub(crate) fn get(
        &self,
        engine: &mut Engine,
        key: &Atom,
        receiver: &Value,
        host: &mut impl Addons,
    ) -> Result<Value, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "get", host)? else {
            return engine.reading(
                View {
                    base: &self.target,
                    receiver,
                    key: key.clone(),
                },
                host,
            );
        };
        let result = engine.apply(
            trap,
            Invocation {
                receiver: delegate,
                arguments: vec![self.target.clone(), atom(key), receiver.clone()],
            },
            host,
        )?;
        if let Some(property) = engine.observing(&self.target, key, host)?
            && !property.configurable
        {
            match property.content {
                Content::Data {
                    value,
                    writable: false,
                } if !same(&value, &result) => {
                    return Err(engine.raise(Error::Type, "Proxy get violated fixed data property"));
                }
                Content::Accessor { get: None, .. } if result != Value::Undefined => {
                    return Err(engine.raise(Error::Type, "Proxy get violated getter absence"));
                }
                _ => (),
            }
        }
        Ok(result)
    }

    pub(crate) fn set(
        &self,
        engine: &mut Engine,
        key: &Atom,
        pair: (Value, &Value),
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let (value, receiver) = pair;
        let Some((delegate, trap)) = self.trap(engine, "set", host)? else {
            return engine.attempting(
                View {
                    base: &self.target,
                    receiver,
                    key: key.clone(),
                },
                value,
                host,
            );
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![
                        self.target.clone(),
                        atom(key),
                        value.clone(),
                        receiver.clone(),
                    ],
                },
                host,
            )?
            .truth();
        if result
            && let Some(property) = engine.observing(&self.target, key, host)?
            && !property.configurable
        {
            match property.content {
                Content::Data {
                    value: old,
                    writable: false,
                } if !same(&old, &value) => {
                    return Err(engine.raise(Error::Type, "Proxy set violated fixed data property"));
                }
                Content::Accessor { set: None, .. } => {
                    return Err(engine.raise(Error::Type, "Proxy set violated setter absence"));
                }
                _ => (),
            }
        }
        Ok(result)
    }

    pub(crate) fn has(
        &self,
        engine: &mut Engine,
        key: &Atom,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "has", host)? else {
            return engine.checking(&self.target, key, host);
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone(), atom(key)],
                },
                host,
            )?
            .truth();
        if !result
            && let Some(property) = engine.observing(&self.target, key, host)?
            && (!property.configurable || !engine.testing(&self.target, host)?)
        {
            return Err(engine.raise(Error::Type, "Proxy has concealed target property"));
        }
        Ok(result)
    }

    pub(crate) fn delete(
        &self,
        engine: &mut Engine,
        key: &Atom,
        host: &mut impl Addons,
    ) -> Result<bool, Failure> {
        let Some((delegate, trap)) = self.trap(engine, "deleteProperty", host)? else {
            return engine.removing(&self.target, key, host);
        };
        let result = engine
            .apply(
                trap,
                Invocation {
                    receiver: delegate,
                    arguments: vec![self.target.clone(), atom(key)],
                },
                host,
            )?
            .truth();
        if result
            && let Some(property) = engine.observing(&self.target, key, host)?
            && (!property.configurable || !engine.testing(&self.target, host)?)
        {
            return Err(engine.raise(Error::Type, "Proxy delete concealed target property"));
        }
        Ok(result)
    }
}
