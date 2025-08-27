use jiff::Span;
use pyo3::prelude::*;

/// Uses jiff::fmt::friendly to parse string into a ISO8601 Duration string
/// simply returns None if parsing failed
#[pyfunction]
fn parse_duration(input: String) -> Option<String> {
  input.parse::<Span>().ok().map(|s| s.to_string())
}

#[pymodule]
fn jiff_friendly(m: &Bound<'_, PyModule>) -> PyResult<()> {
  m.add_function(wrap_pyfunction!(parse_duration, m)?)?;
  Ok(())
}
