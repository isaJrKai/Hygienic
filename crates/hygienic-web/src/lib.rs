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

#[derive(Clone)]
pub struct SpecialistCategoryView {
    pub id: String,
    pub name: String,
}
#[derive(Template)]
#[template(path = "pages/specialist_profile.html")]
pub struct SpecialistProfilePage {
    pub title: String,
    pub description: String,
    pub specialist: SpecialistCardView,
    pub services: Vec<SpecialistServiceView>,
    pub categories: Vec<SpecialistCategoryView>,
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
pub struct AddressView {
    pub id: String,
    pub label: String,
    pub recipient_name: String,
    pub phone: String,
    pub landmark: String,
    pub street_detail: String,
    pub zone_name: String,
    pub division: String,
    pub is_default: bool,
}
#[derive(Clone)]
pub struct DeliveryZoneView {
    pub id: String,
    pub name: String,
    pub division: String,
    pub fee: String,
    pub cod_allowed: bool,
}
#[derive(Template)]
#[template(path = "pages/address.html")]
pub struct AddressPage {
    pub title: String,
    pub description: String,
    pub addresses: Vec<AddressView>,
    pub zones: Vec<DeliveryZoneView>,
    pub message: String,
}
#[derive(Clone)]
pub struct ReviewLineView {
    pub name: String,
    pub variant: String,
    pub quantity: String,
    pub line_total: String,
}
#[derive(Clone)]
pub struct ReviewVendorView {
    pub name: String,
    pub subtotal: String,
    pub delivery: String,
    pub total: String,
}
#[derive(Template)]
#[template(path = "pages/review.html")]
pub struct ReviewPage {
    pub title: String,
    pub description: String,
    pub message: String,
    pub quote_id: String,
    pub expires_at: String,
    pub lines: Vec<ReviewLineView>,
    pub vendors: Vec<ReviewVendorView>,
    pub grand_total: String,
    pub payment_method: String,
    pub requires_confirmation: bool,
    pub confirmed: bool,
    pub idempotency_key: String,
}
#[derive(Template)]
#[template(path = "partials/payment_status.html")]
pub struct PaymentStatusFragment {
    pub order_id: String,
    pub label: String,
    pub detail: String,
    pub terminal: bool,
}
#[derive(Template)]
#[template(path = "pages/shop.html")]
pub struct ShopPage {
    pub title: String,
    pub description: String,
    pub name: String,
    pub tagline: String,
    pub shop_description: String,
    pub division: String,
    pub products: Vec<ProductCard>,
}
#[derive(Clone)]
pub struct VendorSummaryView {
    pub name: String,
    pub slug: String,
    pub status: String,
    pub division: String,
    pub href: String,
}
#[derive(Template)]
#[template(path = "pages/shop_portal.html")]
pub struct ShopPortalPage {
    pub title: String,
    pub description: String,
    pub vendors: Vec<VendorSummaryView>,
}
#[derive(Clone)]
pub struct OrderView {
    pub order_number: String,
    pub vendor_name: String,
    pub status_label: String,
    pub status_class: String,
    pub total: String,
    pub placed_at: String,
    pub href: String,
}
#[derive(Template)]
#[template(path = "pages/orders.html")]
pub struct OrdersPage {
    pub title: String,
    pub description: String,
    pub orders: Vec<OrderView>,
}
#[derive(Clone)]
pub struct OrderItemView {
    pub name: String,
    pub variant: String,
    pub quantity: String,
    pub unit_price: String,
    pub total: String,
}
#[derive(Template)]
#[template(path = "pages/order_detail.html")]
pub struct OrderDetailPage {
    pub title: String,
    pub description: String,
    pub order_number: String,
    pub vendor_name: String,
    pub status_label: String,
    pub status_class: String,
    pub total: String,
    pub placed_at: String,
    pub items: Vec<OrderItemView>,
    pub recipient_name: String,
    pub recipient_phone: String,
    pub landmark: String,
    pub street_detail: String,
}
#[derive(Clone)]
pub struct PendingOrderView {
    pub order_id: String,
    pub order_number: String,
    pub amount: String,
    pub provider: String,
    pub reference: String,
    pub payer_masked: String,
    pub status_label: String,
}
#[derive(Template)]
#[template(path = "pages/payment_pending.html")]
pub struct PaymentPendingPage {
    pub title: String,
    pub description: String,
    pub orders: Vec<PendingOrderView>,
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
    pub specialist_id: String,
    pub specialist_slug: String,
    pub service_id: String,
    pub category_id: String,
    pub idempotency_key: String,
}

#[derive(Template)]
#[template(path = "partials/search_results.html")]
pub struct SearchResultsFragment {
    pub products: Vec<ProductCard>,
}

#[derive(Clone)]
pub struct BookingView {
    pub id: String,
    pub booking_number: String,
    pub specialist_name: String,
    pub service_title: String,
    pub mode: String,
    pub status_label: String,
    pub status_class: String,
    pub scheduled: String,
    pub price: String,
    pub href: String,
}
#[derive(Template)]
#[template(path = "pages/bookings.html")]
pub struct BookingsPage {
    pub title: String,
    pub description: String,
    pub bookings: Vec<BookingView>,
}
#[derive(Clone)]
pub struct ConsultMessageView {
    pub sender_label: String,
    pub sent_at: String,
    pub body: String,
}
#[derive(Template)]
#[template(path = "pages/consult_room.html")]
pub struct ConsultRoomPage {
    pub title: String,
    pub description: String,
    pub booking_id: String,
    pub booking_number: String,
    pub specialist_name: String,
    pub service_title: String,
    pub mode: String,
    pub status_label: String,
    pub status_class: String,
    pub scheduled: String,
    pub price: String,
    pub messages: Vec<ConsultMessageView>,
    pub can_message: bool,
    pub pending_payment: bool,
    pub completed: bool,
}
#[derive(Template)]
#[template(path = "partials/message_list.html")]
pub struct MessageListFragment {
    pub messages: Vec<ConsultMessageView>,
}
#[derive(Template)]
#[template(path = "partials/message_item.html")]
pub struct MessageItemFragment {
    pub message: ConsultMessageView,
}
#[derive(Template)]
#[template(path = "partials/booking_status.html")]
pub struct BookingStatusFragment {
    pub booking_id: String,
    pub label: String,
    pub detail: String,
    pub terminal: bool,
}

#[derive(Clone)]
pub struct VendorProductRow {
    pub id: String,
    pub name: String,
    pub status: String,
    pub variants: String,
    pub stock: String,
    pub updated_at: String,
    pub href: String,
    pub can_submit: bool,
}
#[derive(Template)]
#[template(path = "pages/vendor_dashboard.html")]
pub struct VendorDashboardPage {
    pub title: String,
    pub description: String,
    pub vendor_id: String,
    pub vendor_name: String,
    pub vendor_status: String,
    pub active_products: String,
    pub orders_to_fulfil: String,
    pub orders_in_transit: String,
    pub low_stock_variants: String,
    pub payable_balance: String,
}
#[derive(Template)]
#[template(path = "pages/vendor_products.html")]
pub struct VendorProductsPage {
    pub title: String,
    pub description: String,
    pub vendor_id: String,
    pub products: Vec<VendorProductRow>,
}
#[derive(Clone)]
pub struct VendorOrderRow {
    pub id: String,
    pub order_number: String,
    pub status: String,
    pub status_class: String,
    pub payment_method: String,
    pub total: String,
    pub placed_at: String,
    pub version: String,
    pub discreet: bool,
    pub can_pack: bool,
    pub can_dispatch: bool,
    pub can_cancel: bool,
}
#[derive(Template)]
#[template(path = "pages/vendor_orders.html")]
pub struct VendorOrdersPage {
    pub title: String,
    pub description: String,
    pub orders: Vec<VendorOrderRow>,
}
#[derive(Clone)]
pub struct VendorInventoryRow {
    pub variant_id: String,
    pub product_name: String,
    pub label: String,
    pub sku: String,
    pub stock: String,
    pub reserved: String,
    pub available: String,
    pub low_threshold: String,
}
#[derive(Template)]
#[template(path = "pages/vendor_inventory.html")]
pub struct VendorInventoryPage {
    pub title: String,
    pub description: String,
    pub rows: Vec<VendorInventoryRow>,
}

#[derive(Template)]
#[template(path = "pages/vendor_product_form.html")]
pub struct VendorProductFormPage {
    pub title: String,
    pub description: String,
    pub categories: Vec<VendorCategoryView>,
}
#[derive(Clone)]
pub struct VendorCategoryView {
    pub id: String,
    pub name: String,
}
#[derive(Clone)]
pub struct VendorVariantRow {
    pub id: String,
    pub sku: String,
    pub label: String,
    pub price: String,
    pub stock: String,
    pub reserved: String,
    pub active: bool,
}
#[derive(Template)]
#[template(path = "pages/vendor_variants.html")]
pub struct VendorVariantsPage {
    pub title: String,
    pub description: String,
    pub product_id: String,
    pub product_name: String,
    pub product_status: String,
    pub variants: Vec<VendorVariantRow>,
}

#[derive(Clone)]
pub struct AgentSummaryView {
    pub id: String,
    pub name: String,
    pub client_id: String,
    pub scopes: String,
    pub per_order_limit: String,
    pub daily_limit: String,
    pub requires_confirmation: bool,
    pub status: String,
    pub expires_at: String,
    pub last_used: String,
}
#[derive(Template)]
#[template(path = "pages/agents.html")]
pub struct AgentsPage {
    pub title: String,
    pub description: String,
    pub agents: Vec<AgentSummaryView>,
}
#[derive(Template)]
#[template(path = "pages/agent_created.html")]
pub struct AgentCreatedPage {
    pub title: String,
    pub description: String,
    pub name: String,
    pub client_id: String,
    pub token: String,
    pub scopes: String,
    pub expires_at: String,
}

#[derive(Clone)]
pub struct AdminCategoryOption {
    pub id: String,
    pub name: String,
    pub selected: bool,
}
#[derive(Clone)]
pub struct AdminQueueItem {
    pub id: String,
    pub name: String,
    pub status: String,
    pub submitted_at: String,
    pub categories: Vec<AdminCategoryOption>,
    pub requires_categories: bool,
}
#[derive(Template)]
#[template(path = "pages/admin_queue.html")]
pub struct AdminQueuePage {
    pub title: String,
    pub description: String,
    pub queue_title: String,
    pub entity_type: String,
    pub items: Vec<AdminQueueItem>,
}
#[derive(Template)]
#[template(path = "pages/admin_dashboard.html")]
pub struct AdminDashboardPage {
    pub title: String,
    pub description: String,
    pub vendors_pending: String,
    pub specialists_pending: String,
    pub products_pending: String,
    pub payout_changes_pending: String,
}
#[derive(Template)]
#[template(path = "pages/admin_sensitive.html")]
pub struct AdminSensitivePage {
    pub title: String,
    pub description: String,
    pub booking_id: String,
    pub messages: Vec<ConsultMessageView>,
    pub has_messages: bool,
}

#[derive(Template)]
#[template(path = "pages/vendor_register.html")]
pub struct VendorRegistrationPage {
    pub title: String,
    pub description: String,
    pub divisions: Vec<String>,
}

#[derive(Template)]
#[template(path = "pages/specialist_dashboard.html")]
pub struct SpecialistDashboardPage {
    pub title: String,
    pub description: String,
    pub display_name: String,
    pub status: String,
    pub upcoming: String,
    pub active: String,
    pub completed: String,
    pub rating: String,
    pub payable: String,
}
#[derive(Clone)]
pub struct SpecialistBookingRow {
    pub id: String,
    pub booking_number: String,
    pub client_first_name: String,
    pub service_title: String,
    pub mode: String,
    pub status: String,
    pub status_class: String,
    pub scheduled: String,
    pub price: String,
    pub version: String,
    pub can_start: bool,
    pub can_complete: bool,
    pub can_no_show: bool,
}
#[derive(Template)]
#[template(path = "pages/specialist_bookings.html")]
pub struct SpecialistBookingsPage {
    pub title: String,
    pub description: String,
    pub bookings: Vec<SpecialistBookingRow>,
}
#[derive(Clone)]
pub struct AvailabilityRuleView {
    pub weekday: String,
    pub hours: String,
}
#[derive(Template)]
#[template(path = "pages/specialist_availability.html")]
pub struct SpecialistAvailabilityPage {
    pub title: String,
    pub description: String,
    pub rules: Vec<AvailabilityRuleView>,
}
#[derive(Template)]
#[template(path = "pages/specialist_services.html")]
pub struct SpecialistServicesPage {
    pub title: String,
    pub description: String,
    pub services: Vec<SpecialistServiceView>,
}

#[derive(Template)]
#[template(path = "pages/help.html")]
pub struct HelpPage {
    pub title: String,
    pub description: String,
}

pub trait PageTemplate {
    fn render_html(&self) -> Result<String, askama::Error>;
}
impl<T: Template> PageTemplate for T {
    fn render_html(&self) -> Result<String, askama::Error> {
        self.render()
    }
}

#[cfg(test)]
mod payment_status_fragment_tests {
    use super::{PageTemplate, PaymentStatusFragment};

    #[test]
    fn pending_payment_fragment_keeps_polling() {
        let html = PaymentStatusFragment {
            order_id: "00000000-0000-4000-8000-000000000001".into(),
            label: "Waiting for your payment".into(),
            detail: "Waiting for a verified provider result.".into(),
            terminal: false,
        }
        .render_html()
        .expect("pending payment fragment should render");

        assert!(html
            .contains("hx-get=\"/partials/orders/00000000-0000-4000-8000-000000000001/status\""));
        assert!(html.contains("hx-trigger=\"every 5s\""));
        assert!(html.contains("hx-swap=\"outerHTML\""));
    }

    #[test]
    fn terminal_payment_fragment_stops_polling() {
        let html = PaymentStatusFragment {
            order_id: "00000000-0000-4000-8000-000000000001".into(),
            label: "Payment confirmed".into(),
            detail: "The payment provider has verified this payment.".into(),
            terminal: true,
        }
        .render_html()
        .expect("terminal payment fragment should render");

        assert!(!html.contains("hx-get="));
        assert!(!html.contains("hx-trigger="));
    }
}
