import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {CheckoutClient} from "@/components/checkout-client";
export const metadata:Metadata={title:"Delivery and checkout"};
export const dynamic="force-dynamic";
type Cart={cart_id:string;subtotal_ugx:number;items:{variant_id:string;product_id:string;product_name:string;variant_label:string;price_ugx:number;qty:number;line_total_ugx:number;available_qty:number}[]};
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
export default async function CheckoutPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fcheckout");
 const [cart,addresses,zones]=await Promise.all([privateApi<Cart>("/v1/cart"),privateApi<Address[]>("/v1/addresses"),privateApi<Zone[]>("/v1/delivery-zones")]);
 if(!cart?.items?.length)return <div className="shell page-shell"><div className="catalogue-empty"><div className="empty-orbit">♡</div><div><h2>Your shopping bag is empty.</h2><p>Add a product before checking out.</p><Link className="button button-primary" href="/discover">Explore the marketplace</Link></div></div></div>;
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/cart">Your bag</Link><span>/</span><span>Delivery and checkout</span></div><div className="discover-heading"><div><p className="eyebrow">A CLEARER WAY TO CHECK OUT</p><h1>Delivery, then done.</h1><p>Choose an address, review the real delivery costs, and confirm your order.</p></div></div><CheckoutClient initialCart={cart} initialAddresses={addresses||[]} zones={zones||[]}/></div>;
}