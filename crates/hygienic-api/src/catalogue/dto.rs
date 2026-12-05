use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct DomainDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub icon: Option<String>,
    pub blurb: Option<String>,
}
#[derive(Debug, Deserialize)]
pub struct CategoryQuery {
    pub domain_slug: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct CategoryDto {
    pub id: Uuid,
    pub domain_id: Uuid,
    pub slug: String,
    pub name: String,
    pub sensitivity: String,
    pub age_scope: String,
    pub allows_consultation: bool,
    pub restricted: bool,
}
#[derive(Debug, Deserialize)]
pub struct ProductSearchQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub domain: Option<String>,
    pub vendor: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}
impl ProductSearchQuery {
    pub fn normalised(self) -> Self {
        Self {
            q: self
                .q
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            category: self.category,
            domain: self.domain,
            vendor: self.vendor,
            limit: self.limit.clamp(1, 50),
            offset: self.offset.max(0),
        }
    }
}
fn default_limit() -> i64 {
    24
}

#[derive(Debug, Serialize)]
pub struct ProductCardDto {
    pub product_id: Uuid,
    pub variant_id: Uuid,
    pub product_slug: String,
    pub name: String,
    pub brand: Option<String>,
    pub vendor_name: String,
    pub vendor_slug: String,
    pub category_slug: String,
    pub price_ugx: i64,
    pub compare_at_ugx: Option<i64>,
    pub available_qty: i32,
    pub image_key: Option<String>,
}
#[derive(Debug, Serialize)]
pub struct ProductSearchResponse {
    pub items: Vec<ProductCardDto>,
    pub limit: i64,
    pub offset: i64,
}
#[derive(Debug, Serialize)]
pub struct ProductVariantDto {
    pub id: Uuid,
    pub sku: String,
    pub label: String,
    pub price_ugx: i64,
    pub compare_at_ugx: Option<i64>,
    pub available_qty: i32,
    pub is_active: bool,
}
#[derive(Debug, Serialize)]
pub struct ProductImageDto {
    pub object_key: String,
    pub alt_text: String,
    pub width_px: i32,
    pub height_px: i32,
}
#[derive(Debug, Serialize)]
pub struct ProductDetailDto {
    pub product_id: Uuid,
    pub vendor_id: Uuid,
    pub vendor_slug: String,
    pub vendor_name: String,
    pub category_slug: String,
    pub domain_slug: String,
    pub sensitivity: String,
    pub age_scope: String,
    pub slug: String,
    pub name: String,
    pub brand: Option<String>,
    pub description: Option<String>,
    pub ingredients: Option<String>,
    pub usage_notes: Option<String>,
    pub attributes: serde_json::Value,
    pub variants: Vec<ProductVariantDto>,
    pub images: Vec<ProductImageDto>,
}
