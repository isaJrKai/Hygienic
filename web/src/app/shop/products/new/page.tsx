import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {getCategories} from "@/lib/api";
import {privateApi} from "@/lib/private-api";
import {VendorProductForm} from "@/components/vendor-product-form";
import {WorkspaceNavigation} from "@/components/workspace-navigation";
export const metadata:Metadata={title:"Add a product"};
type VendorSummary={vendor_id:string};
export default async function NewProduct(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fproducts%2Fnew");
 const [categories,vendor]=await Promise.all([getCategories(),privateApi<VendorSummary>("/v1/vendor")]);
 if(!vendor?.vendor_id)return <div className="shell page-shell"><div className="catalogue-empty"><div className="empty-orbit">H</div><div><p className="eyebrow">SHOP ACCESS</p><h3>No active shop is connected.</h3><p>Register your business or return to your shop workspace before adding products.</p><Link className="button button-primary" href="/shop/register">Register your shop</Link></div></div></div>;
 return <div className="shell page-shell workspace-layout"><WorkspaceNavigation area="shop" active="products"/><div className="workspace-main form-page"><div className="breadcrumbs"><Link href="/shop/dashboard">Shop workspace</Link><span>/</span><Link href="/shop/products">Products</Link><span>/</span><span>New</span></div><div className="form-page-intro"><p className="eyebrow">BUILD YOUR CATALOGUE</p><h1>Add a product.</h1><p>Accurate product details and stock help customers make confident choices. Your listing is reviewed before it goes live.</p></div><VendorProductForm categories={categories.map(c=>({id:c.id,name:c.name}))} vendorId={vendor.vendor_id}/></div></div>;
}