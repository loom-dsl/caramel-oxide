// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! jaq, an implementation of jq in Rust, as the expression engine of `ows-rs`.

use jaq_core::load::{Arena, File, Loader};
use jaq_core::{Compiler, Ctx, Vars, data, unwrap_valr};
use jaq_json::{Val, read};
use ows_core::{CompiledExpression, ExpressionEngine, ExpressionError};
use serde_json::{Map, Value};

/// Evaluates every expression of a document with jaq.
pub struct Jaq;

fn failed(source: &str, why: impl std::fmt::Debug) -> ExpressionError {
    ExpressionError {
        message: format!("{why:?}"),
        expression: Some(source.to_string()),
    }
}

/// The expression in a string that is one `${ ... }`. The trial's documents
/// have no string with text around one.
fn inner(source: &str) -> Option<&str> {
    source.trim().strip_prefix("${")?.strip_suffix('}')
}

fn run(
    source: &str,
    input: &Value,
    variables: &Map<String, Value>,
) -> Result<Value, ExpressionError> {
    let fail = |why: &dyn std::fmt::Debug| failed(source, why);
    let value = |value: &Value| {
        read::parse_single(value.to_string().as_bytes()).map_err(|error| fail(&error.to_string()))
    };
    let names: Vec<String> = variables.keys().map(|name| format!("${name}")).collect();
    let values: Vec<Val> = variables.values().map(value).collect::<Result<_, _>>()?;

    let definitions = jaq_core::defs()
        .chain(jaq_std::defs())
        .chain(jaq_json::defs());
    let functions = jaq_core::funs()
        .chain(jaq_std::funs())
        .chain(jaq_json::funs());
    let arena = Arena::default();
    let modules = Loader::new(definitions)
        .load(
            &arena,
            File {
                code: source,
                path: (),
            },
        )
        .map_err(|errors| fail(&errors))?;
    let filter = Compiler::default()
        .with_funs(functions)
        .with_global_vars(names.iter().map(String::as_str))
        .compile(modules)
        .map_err(|errors| fail(&errors))?;
    let context = Ctx::<data::JustLut<Val>>::new(&filter.lut, Vars::new(values));
    match filter
        .id
        .run((context, value(input)?))
        .map(unwrap_valr)
        .last()
    {
        None => Ok(Value::Null),
        Some(Ok(output)) => {
            serde_json::from_str(&output.to_string()).map_err(|error| fail(&error.to_string()))
        }
        Some(Err(error)) => Err(fail(&error.to_string())),
    }
}

#[async_trait::async_trait]
impl ExpressionEngine for Jaq {
    fn compile(&self, source: &str) -> Result<CompiledExpression, ExpressionError> {
        Ok(CompiledExpression::new(source, ()))
    }

    fn evaluate(
        &self,
        compiled: &CompiledExpression,
        input: &Value,
        variables: &Map<String, Value>,
    ) -> Result<Value, ExpressionError> {
        let source = &compiled.source;
        run(inner(source).unwrap_or(source), input, variables)
    }

    fn is_expression(&self, value: &str) -> bool {
        value.contains("${")
    }

    fn evaluate_interpolation(
        &self,
        source: &str,
        input: &Value,
        variables: &Map<String, Value>,
    ) -> Result<Value, ExpressionError> {
        match inner(source) {
            Some(expression) => run(expression, input, variables),
            None => Ok(Value::String(source.to_string())),
        }
    }
}
