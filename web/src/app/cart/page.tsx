import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {formatUGX,productImageUrl} from "@/lib/format";
import {CartClient,PendingCartAdd} from "@/components/cart-client";
import {Clock3,ShoppingBag} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {ButtonLink} from "@/components/ui/button";
export const metadata:Metadata={title:"Your shopping bag"};
export const dynamic="force-dynamic";
type Cart={cart_id:string;subtotal_ugx:number;items:{variant_id:string;product_id:string;product_name:string;variant_label:string;qty:number;line_total_ugx:number;available_qty:number;image_key?:string|null}[]};
type Props={searchParams:Promise<{add?:string|string[]}>};
const UUID_PATTERN=/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
export default async function CartPage({searchParams}:Props){
 const params=await searchParams;
 const rawAdd=Array.isArray(params.add)?params.add[0]:params.add;
 const pendingAdd=rawAdd&&UUID_PATTERN.test(rawAdd)?rawAdd:null;
 const supabase=await createClient();const {data:claims}=await supabase.auth.getClaims();
 if(!claims?.claims){
  const next=pendingAdd?"/cart?add="+encodeURIComponent(pendingAdd):"/cart";
  redirect("/sign-in?next="+encodeURIComponent(next));
 }
 const {data:session}=await supabase.auth.getSession();let cart:Cart|null=null;let failed=false;
 if(session.session?.access_token){try{const base=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");const response=await fetch(base+"/v1/cart",{headers:{authorization:"Bearer "+session.session.access_token,accept:"application/json"},cache:"no-store"});if(response.ok)cart=(await response.json()).data;else failed=true;}catch{failed=true;}}
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><span>Your bag</span></div><div className="discover-heading"><div><p className="eyebrow">YOUR BAG</p><h1>Your shopping bag.</h1></div></div>
 <PendingCartAdd variantId={pendingAdd}/>
 {failed?<EmptyState className="catalogue-empty" icon={<Clock3 size={28}/>} title="Your bag is taking a little break." description="We could not reach the shopping service. Your items have not been changed." action={{label:"Back to the marketplace",href:"/discover",variant:"outline"}}/>:cart?.items?.length?<div className="cart-page-layout"><section className="cart-item-list">{cart.items.map(item=>{const image=productImageUrl(item.image_key);return <article className="cart-item" key={item.variant_id}><Link href={"/product/"+item.product_id} className="cart-thumb">{image?<img src={image} alt=""/>:<span>H</span>}</Link><div className="cart-item-copy"><Link href={"/product/"+item.product_id}>{item.product_name}</Link><span>{item.variant_label}</span>{item.qty>item.available_qty&&<em>Only {item.available_qty} available</em>}</div><strong>{formatUGX(item.line_total_ugx)}</strong><CartClient variantId={item.variant_id} qty={item.qty} availableQty={item.available_qty}/></article>})}</section><aside className="cart-summary"><p className="eyebrow">ORDER SUMMARY</p><div><span>Subtotal</span><strong>{formatUGX(cart.subtotal_ugx)}</strong></div><p>Delivery is calculated after your address and service area are confirmed.</p><ButtonLink className="button-wide" href="/checkout">Continue to delivery</ButtonLink><small>Your delivery area and final costs are checked before you confirm.</small></aside></div>:!failed?<EmptyState className="catalogue-empty" icon={<ShoppingBag size={28}/>} title="Your bag is empty." description="Your selected items will appear here when you add them to your bag." action={{label:"Explore the marketplace",href:"/discover"}}/>:null}</div>;
}
