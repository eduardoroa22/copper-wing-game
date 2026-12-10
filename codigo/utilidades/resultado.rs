use std::error::Error;

pub type Resultado<T> = Result<T, Box<dyn Error>>;
