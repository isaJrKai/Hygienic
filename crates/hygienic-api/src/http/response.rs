use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiOk<T> {
    pub data: T,
}
impl<T> ApiOk<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}
