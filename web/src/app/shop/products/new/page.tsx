import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {getCategories} from "@/lib/api";
import {VendorProductForm} from "@/components/vendor-product-form";
export const metadata:Metadata={title:"Add a product"};
export default async function NewProduct(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fproducts%2Fnew");
 const categories=await getCategories();
 return <div className="shell page-shell form-page"><div className="breadcrumbs"><Link href="/shop/dashboard">Shop workspace</Link><span>/</span><Link href="/shop/products">Products</Link><span>/</span><span>New</span></div><div className="form-page-intro"><p className="eyebrow">BUILD YOUR CATALOGUE</p><h1>Add a product.</h1><p>Accurate product details and stock help customers make confident choices. Your listing is reviewed before it goes live.</p></div><VendorProductForm categories={categories.map(c=>({id:c.id,name:c.name}))}/></div>;
}