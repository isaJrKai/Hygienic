import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {CheckoutClient} from "@/components/checkout-client";
import {EmptyState} from "@/components/ui/empty-state";
import {Clock3,ShoppingBag} from "lucide-react";
export const metadata:Metadata={title:"Delivery and checkout"};
export const dynamic="force-dynamic";
type Cart={cart_id:string;subtotal_ugx:number;items:{variant_id:string;product_id:string;product_name:string;variant_label:string;price_ugx:number;qty:number;line_total_ugx:number;available_qty:number}[]};
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
export default async function CheckoutPage(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fcheckout");
 const [cart,addresses,zones]=await Promise.all([privateApi<Cart>("/v1/cart"),privateApi<Address[]>("/v1/addresses"),privateApi<Zone[]>("/v1/delivery-zones")]);
 if(!cart)return <div className="shell page-shell"><div className="page-heading"><div><p className="eyebrow">DELIVERY DETAILS</p><h1>Checkout is temporarily unavailable.</h1></div></div><EmptyState className="catalogue-empty" icon={<Clock3 size={28}/>} title="We could not load your bag." description="Your items have not been changed. Please try again or return to the marketplace." action={{label:"Explore the marketplace",href:"/discover"}}/></div>;
 if(!cart.items.length)return <div className="shell page-shell"><div className="page-heading"><div><p className="eyebrow">DELIVERY DETAILS</p><h1>Nothing to check out yet.</h1></div></div><EmptyState className="catalogue-empty" icon={<ShoppingBag size={28}/>} title="Your bag is empty." description="Add something to your bag before you continue to delivery." action={{label:"Explore the marketplace",href:"/discover"}}/></div>;
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/cart">Your bag</Link><span>/</span><span>Delivery and checkout</span></div><div className="page-heading"><div><p className="eyebrow">DELIVERY DETAILS</p><h1>Review your order.</h1><p>Choose where your order should go and check the full cost before confirming.</p></div></div><CheckoutClient initialCart={cart} initialAddresses={addresses||[]} zones={zones||[]}/></div>;
}