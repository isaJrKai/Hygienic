use askama::Template;

#[derive(Clone)]
pub struct DomainView {
    pub name: String,
    pub slug: String,
    pub blurb: String,
    pub icon: String,
}
#[derive(Clone)]
pub struct CategoryView {
    pub name: String,
    pub slug: String,
}
#[derive(Clone)]
pub struct ProductCard {
    pub name: String,
    pub brand: String,
    pub vendor_name: String,
    pub price: String,
    pub href: String,
    pub image_url: String,
    pub availability: String,
}
#[derive(Template)]
#[template(path = "pages/home.html")]
pub struct HomePage {
    pub title: String,
    pub description: String,
    pub domains: Vec<DomainView>,
    pub categories: Vec<CategoryView>,
    pub products: Vec<ProductCard>,
}
#[derive(Template)]
#[template(path = "pages/discover.html")]
pub struct DiscoverPage {
    pub title: String,
    pub description: String,
    pub heading: String,
    pub query: String,
    pub categories: Vec<CategoryView>,
    pub products: Vec<ProductCard>,
}
#[derive(Clone)]
pub struct VariantView {
    pub id: String,
    pub label: String,
    pub price: String,
    pub availability: String,
    pub disabled: bool,
    pub selected: bool,
}
#[derive(Template)]
#[template(path = "pages/product.html")]
pub struct ProductPage {
    pub title: String,
    pub description: String,
    pub name: String,
    pub brand: String,
    pub vendor_name: String,
    pub vendor_slug: String,
    pub product_slug: String,
    pub hero_image: String,
    pub image_alt: String,
    pub product_description: String,
    pub ingredients: String,
    pub usage_notes: String,
    pub variants: Vec<VariantView>,
    pub has_available_variant: bool,
}
#[derive(Template)]
#[template(path = "pages/message.html")]
pub struct MessagePage {
    pub title: String,
    pub description: String,
    pub heading: String,
    pub message: String,
    pub action_href: String,
    pub action_label: String,
}
#[derive(Clone)]
pub struct SpecialistCardView {
    pub id: String,
    pub slug: String,
    pub display_name: String,
    pub specialist_type: String,
    pub scope_label: String,
    pub headline: String,
    pub languages: String,
    pub rating: Option<String>,
}
#[derive(Template)]
#[template(path = "pages/account.html")]
pub struct AccountPage {
    pub title: String,
    pub description: String,
}

#[derive(Template)]
#[template(path = "pages/sign_in.html")]
pub struct SignInPage {
    pub title: String,
    pub description: String,
    pub email: String,
    pub next: String,
    pub message: String,
}
#[derive(Template)]
#[template(path = "pages/verify.html")]
pub struct VerifyPage {
    pub title: String,
    pub description: String,
    pub email: String,
    pub next: String,
    pub message: String,
}

#[derive(Template)]
#[template(path = "pages/specialists.html")]
pub struct SpecialistsPage {
    pub title: String,
    pub description: String,
    pub specialist_type: String,
    pub mode: String,
    pub specialists: Vec<SpecialistCardView>,
}

#[derive(Template)]
#[template(path = "pages/specialist_profile.html")]
pub struct SpecialistProfilePage {
    pub title: String,
    pub description: String,
    pub specialist: SpecialistCardView,
    pub services: Vec<SpecialistServiceView>,
}
#[derive(Clone)]
pub struct SpecialistServiceView {
    pub id: String,
    pub title: String,
    pub mode: String,
    pub duration: String,
    pub price: String,
}

#[derive(Clone)]
pub struct CartItemView {
    pub variant_id: String,
    pub product_name: String,
    pub variant_label: String,
    pub unit_price: String,
    pub quantity: i32,
    pub line_total: String,
    pub available_qty: i32,
    pub image_url: String,
    pub unavailable: bool,
}
#[derive(Template)]
#[template(path = "pages/cart.html")]
pub struct CartPage {
    pub title: String,
    pub description: String,
    pub items: Vec<CartItemView>,
    pub subtotal: String,
    pub has_unavailable_items: bool,
}

#[derive(Clone)]
pub struct SlotView {
    pub start_utc: String,
    pub label: String,
}
#[derive(Template)]
#[template(path = "partials/slot_grid.html")]
pub struct SlotGridPage {
    pub slots: Vec<SlotView>,
}

#[derive(Template)]
#[template(path = "partials/search_results.html")]
pub struct SearchResultsFragment {
    pub products: Vec<ProductCard>,
}

pub trait PageTemplate {
    fn render_html(&self) -> Result<String, askama::Error>;
}
impl<T: Template> PageTemplate for T {
    fn render_html(&self) -> Result<String, askama::Error> {
        self.render()
    }
}
