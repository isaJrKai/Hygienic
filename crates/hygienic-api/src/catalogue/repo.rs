use crate::{catalogue::dto::*, error::ApiError};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn list_domains(pool: &PgPool) -> Result<Vec<DomainDto>, ApiError> {
    let rows = sqlx::query_as!(
        DomainDto,
        r#"SELECT id, slug::text AS "slug!", name AS "name!", icon, blurb
             FROM app.hygiene_domains ORDER BY sort_order, name"#
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_categories(
    pool: &PgPool,
    query: CategoryQuery,
) -> Result<Vec<CategoryDto>, ApiError> {
    let rows = sqlx::query_as!(
        CategoryDto,
        r#"SELECT c.id, c.domain_id, c.slug::text AS "slug!", c.name AS "name!",
                  c.sensitivity::text AS "sensitivity!", c.age_scope::text AS "age_scope!",
                  c.allows_consultation, c.restricted
             FROM app.categories c
             JOIN app.hygiene_domains d ON d.id = c.domain_id
            WHERE c.is_active AND ($1::text IS NULL OR d.slug::text = $1)
            ORDER BY d.sort_order, c.sort_order, c.name"#,
        query.domain_slug
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn search_products(
    pool: &PgPool,
    query: ProductSearchQuery,
) -> Result<ProductSearchResponse, ApiError> {
    let rows = sqlx::query_as!(
        ProductCardDto,
        r#"SELECT p.id AS product_id, pv.id AS variant_id, p.slug::text AS "product_slug!",
                  p.name AS "name!", p.brand, v.name AS "vendor_name!", v.slug::text AS "vendor_slug!",
                  c.slug::text AS "category_slug!", pv.price_ugx, pv.compare_at_ugx,
                  GREATEST(pv.stock_qty - pv.reserved_qty, 0)::int AS "available_qty!",
                  (SELECT i.object_key FROM app.product_images i WHERE i.product_id = p.id
                   ORDER BY i.sort_order, i.created_at LIMIT 1) AS image_key
             FROM app.products p
             JOIN app.product_variants pv ON pv.product_id = p.id AND pv.is_active
             JOIN app.vendors v ON v.id = p.vendor_id
             JOIN app.categories c ON c.id = p.category_id
             JOIN app.hygiene_domains d ON d.id = c.domain_id
            WHERE p.status = 'active' AND p.deleted_at IS NULL
              AND v.status = 'approved' AND v.deleted_at IS NULL
              AND ($1::text IS NULL OR p.search_vector @@ plainto_tsquery('simple', $1) OR p.name ILIKE '%' || $1 || '%')
              AND ($2::text IS NULL OR c.slug::text = $2)
              AND ($3::text IS NULL OR d.slug::text = $3)
              AND ($4::text IS NULL OR v.slug::text = $4)
            ORDER BY CASE WHEN $1::text IS NULL THEN 0 ELSE ts_rank(p.search_vector, plainto_tsquery('simple', $1)) END DESC,
                     p.updated_at DESC
            LIMIT $5 OFFSET $6"#,
        query.q, query.category, query.domain, query.vendor, query.limit, query.offset
    ).fetch_all(pool).await?;
    Ok(ProductSearchResponse {
        items: rows,
        limit: query.limit,
        offset: query.offset,
    })
}

pub async fn product_detail(
    pool: &PgPool,
    product_id: Uuid,
) -> Result<Option<ProductDetailDto>, ApiError> {
    let product = sqlx::query!(
        r#"SELECT p.id AS product_id, p.vendor_id, v.slug::text AS "vendor_slug!", v.name AS "vendor_name!",
                  c.slug::text AS "category_slug!", d.slug::text AS "domain_slug!",
                  c.sensitivity::text AS "sensitivity!", c.age_scope::text AS "age_scope!",
                  p.slug::text AS "slug!", p.name AS "name!", p.brand, p.description, p.ingredients, p.usage_notes, p.attributes
             FROM app.products p
             JOIN app.vendors v ON v.id = p.vendor_id
             JOIN app.categories c ON c.id = p.category_id
             JOIN app.hygiene_domains d ON d.id = c.domain_id
            WHERE p.id = $1 AND p.status = 'active' AND p.deleted_at IS NULL
              AND v.status = 'approved' AND v.deleted_at IS NULL"#,
        product_id
    ).fetch_optional(pool).await?;
    let Some(p) = product else {
        return Ok(None);
    };

    let variants = sqlx::query_as!(
        ProductVariantDto,
        r#"SELECT id, sku, label, price_ugx, compare_at_ugx,
                  GREATEST(stock_qty - reserved_qty, 0)::int AS "available_qty!", is_active
             FROM app.product_variants WHERE product_id = $1 AND is_active
            ORDER BY price_ugx, label"#,
        product_id
    )
    .fetch_all(pool)
    .await?;

    let images = sqlx::query_as!(
        ProductImageDto,
        "SELECT object_key, alt_text, width_px, height_px FROM app.product_images WHERE product_id = $1 ORDER BY sort_order, created_at",
        product_id
    ).fetch_all(pool).await?;

    Ok(Some(ProductDetailDto {
        product_id: p.product_id,
        vendor_id: p.vendor_id,
        vendor_slug: p.vendor_slug,
        vendor_name: p.vendor_name,
        category_slug: p.category_slug,
        domain_slug: p.domain_slug,
        sensitivity: p.sensitivity,
        age_scope: p.age_scope,
        slug: p.slug,
        name: p.name,
        brand: p.brand,
        description: p.description,
        ingredients: p.ingredients,
        usage_notes: p.usage_notes,
        attributes: p.attributes,
        variants,
        images,
    }))
}
