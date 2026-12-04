use super::{Environment, Parser, Rejection};
use crate::syntax::{Body, Key};

impl Parser {
    pub(super) fn fields(&mut self) -> Result<Vec<(Key, Body)>, Rejection> {
        let mut fields = Vec::new();
        while !self.eat("}") {
            let mut key = self.key()?;
            let body = if self.eat(":") {
                if matches!(&key, Key::Literal(name) if name == "__proto__") {
                    return Err(self.fault("prototype syntax is unsupported"));
                }
                Body::Field(Some(self.expression(0)?))
            } else {
                let accessor = self.accessor();
                if accessor.is_some() {
                    key = self.key()?;
                }
                self.method(Environment::Method, accessor)?
            };
            fields.push((key, body));
            if self.eat("}") {
                break;
            }
            self.expect(",")?;
        }
        Ok(fields)
    }

    pub(super) fn method(
        &mut self,
        context: Environment,
        accessor: Option<bool>,
    ) -> Result<Body, Rejection> {
        let function = self.function(context)?;
        match accessor {
            Some(true) if function.parameters.names().next().is_none() => Ok(Body::Get(function)),
            Some(false)
                if function.parameters.items.len() == 1 && function.parameters.rest.is_none() =>
            {
                Ok(Body::Set(function))
            }
            Some(_) => Err(self.fault("invalid accessor parameter count")),
            None => Ok(Body::Method(function)),
        }
    }
}
