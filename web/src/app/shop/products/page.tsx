import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {formatUGX} from "@/lib/format";
import {VendorStockControl} from "@/components/vendor-stock-control";
import {PackagePlus} from "lucide-react";
import {ButtonLink} from "@/components/ui/button";
import {EmptyState} from "@/components/ui/empty-state";
import {WorkspaceNavigation} from "@/components/workspace-navigation";
export const metadata:Metadata={title:"Your products"};
export const dynamic="force-dynamic";
type Variant={id:string;sku:string;label:string;price_ugx:number;stock_qty:number;reserved_qty:number;low_stock_threshold:number;is_active:boolean};
type Product={id:string;slug:string;name:string;status:string;category_id:string;brand?:string|null;variant_count:number;available_stock:number;min_price_ugx?:number|null;variants:Variant[];updated_at:string};
export default async function ShopProducts(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fproducts");
 const products=await privateApi<Product[]>("/v1/vendor/products");
 return <div className="shell page-shell workspace-layout"><WorkspaceNavigation area="shop" active="products"/><div className="workspace-main"><div className="breadcrumbs"><Link href="/shop/dashboard">Shop workspace</Link><span>/</span><span>Products</span></div>
 <div className="section-heading"><div><p className="eyebrow">YOUR CATALOGUE</p><h2>Products, clearly managed.</h2><p className="section-intro">Only approved products with valid stock appear in the public marketplace.</p></div><ButtonLink href="/shop/products/new">Add product</ButtonLink></div>
 {products?.length?<div className="seller-product-list">{products.map(p=><article key={p.id} className="seller-product-management-card"><div className="seller-product-row"><div><strong>{p.name}</strong><small>{p.brand||"No brand"} · {p.variant_count} {p.variant_count===1?"variant":"variants"}</small></div><span className={"status-pill status-"+p.status}>{p.status.replaceAll("_"," ")}</span><strong>{p.min_price_ugx!=null?formatUGX(p.min_price_ugx):"Price not set"}</strong><span>{p.available_stock} available</span><small>{new Date(p.updated_at).toLocaleDateString("en-UG")}</small></div><VendorStockControl initial={p.variants||[]}/></article>)}</div>:<EmptyState className="catalogue-empty" icon={<PackagePlus size={28}/>} title="Your catalogue starts with one good listing." description="Add a product, its pack size, price and stock. It will go through review before customers can order it." action={{label:"Add your first product",href:"/shop/products/new"}}/>}
 </div></div>;
}