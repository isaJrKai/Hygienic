import type {Metadata} from "next";
import Link from "next/link";
import Image from "next/image";
import {createClient} from "@/lib/supabase/server";

import {ButtonLink} from "@/components/ui/button";
export const metadata:Metadata={title:"For shops and specialists"};
export default async function ShopPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();const signedIn=Boolean(data?.claims);
 return <div className="shell page-shell"><div className="business-hero"><div><p className="eyebrow">FOR SHOPS & SPECIALISTS</p><h1>Bring your business <em>online.</em></h1><p>Choose how to work with Hygienic: sell products or offer professional care.</p><div className="business-actions"><ButtonLink href={signedIn?"/shop/dashboard":"/sign-in?next=%2Fshop%2Fdashboard"}>Shop workspace</ButtonLink><ButtonLink variant="outline" href={signedIn?"/specialist/dashboard":"/sign-in?next=%2Fspecialist%2Fdashboard"}>Offer specialist care</ButtonLink><Link href="/sign-in?next=%2Fshop%2Fdashboard" className="text-link">Partner sign in</Link></div></div><div className="business-art business-photo-art"><Image src="/images/categories/hair-scalp.webp" alt="A care professional providing a hair treatment." fill priority sizes="(max-width: 720px) 100vw, 360px"/><span className="business-photo-label">LOCAL CARE</span></div></div>
 <div className="business-value-grid"><article><span>01</span><h2>Get discovered.</h2><p>Reach customers looking for your products and services.</p></article><article><span>02</span><h2>Run your shop.</h2><p>Update products, stock and orders.</p></article><article><span>03</span><h2>Build trust.</h2><p>Share clear details customers can rely on.</p></article></div></div>;
}