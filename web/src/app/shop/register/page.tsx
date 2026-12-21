import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {VendorRegisterForm} from "@/components/vendor-register-form";
export const dynamic="force-dynamic";
export const metadata:Metadata={title:"Register your shop"};
export default async function VendorRegisterPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fregister");
 return <div className="shell page-shell form-page"><div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><Link href="/shop">For businesses</Link><span>/</span><span>Register</span></div><div className="form-page-intro"><p className="eyebrow">PARTNER WITH HYGIENIC</p><h1>Tell us about your shop.</h1><p>We'll review your details before your store is published. Keep your contact and pickup information accurate.</p></div><VendorRegisterForm/></div>;
}