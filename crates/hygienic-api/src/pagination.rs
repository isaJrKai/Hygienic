use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}
#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub limit: i64,
    pub offset: i64,
}
impl PageQuery {
    pub fn normalised(self) -> Self {
        Self {
            limit: self.limit.clamp(1, 50),
            offset: self.offset.max(0),
        }
    }
}
fn default_limit() -> i64 {
    24
}
