#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! Полиномиальная арифметика для эрмитовых кодов.

mod poly;

pub use poly::{BivariatePolynomial, Exponents, PolynomialError};
