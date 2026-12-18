import type {Metadata} from "next";
import Link from "next/link";
import {createClient} from "@/lib/supabase/server";
import {ArrowUpRight,Store} from "lucide-react";
import {ButtonLink} from "@/components/ui/button";
export const metadata:Metadata={title:"For shops and specialists"};
export default async function ShopPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();const signedIn=Boolean(data?.claims);const target=signedIn?"/shop/register":"/sign-in?next=%2Fshop%2Fregister";
 return <div className="shell page-shell"><div className="business-hero"><div><p className="eyebrow">FOR LOCAL BUSINESSES & PROFESSIONALS</p><h1>Good shops and specialists,<br/><em>better discovered.</em></h1><p>Bring your products and specialist services to a marketplace built around care, trust and everyday wellbeing.</p><div className="business-actions"><ButtonLink href={signedIn?"/shop/dashboard":target}>{signedIn?"Open shop workspace":"Join Hygienic"}</ButtonLink><Link href="/sign-in?next=%2Fshop" className="text-link">Already a partner? Sign in</Link></div></div><div className="business-art"><div className="business-art-circle"><Store size={42}/></div><span>LOCAL CARE<br/>MADE EASIER</span></div></div>
 <div className="business-value-grid"><article><span>01</span><h2>Be easier to find.</h2><p>Help people discover the products and services you already provide.</p></article><article><span>02</span><h2>Keep your work clear.</h2><p>Manage your catalogue, stock and customer orders in one place.</p></article><article><span>03</span><h2>Build trust over time.</h2><p>Verification and thoughtful product information help customers choose well.</p></article></div>
 <div className="business-bottom-cta"><div><p className="eyebrow">START WITH THE RIGHT DETAILS</p><h2>Your next customer is looking for you.</h2><p>Applications are reviewed before your shop can publish products.</p></div><ButtonLink href={target} variant="light" endIcon={<ArrowUpRight size={16}/>}>Get started</ButtonLink></div></div>;
}