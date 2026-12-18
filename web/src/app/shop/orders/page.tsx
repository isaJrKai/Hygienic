import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {formatUGX} from "@/lib/format";
import {VendorOrderActions} from "@/components/vendor-order-actions";
import {Package} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {WorkspaceNavigation} from "@/components/workspace-navigation";
export const metadata:Metadata={title:"Shop orders"};
export const dynamic="force-dynamic";
type Order={id:string;order_number:string;status:string;payment_method:string;total_ugx:number;vendor_net_ugx:number;placed_at:string;version:number;discreet_packaging:boolean};
export default async function ShopOrders(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Forders");
 const orders=await privateApi<Order[]>("/v1/vendor/orders");
 return <div className="shell page-shell workspace-layout"><WorkspaceNavigation area="shop" active="orders"/><div className="workspace-main"><div className="breadcrumbs"><Link href="/shop/dashboard">Shop workspace</Link><span>/</span><span>Orders</span></div><div className="section-heading"><div><p className="eyebrow">FULFILMENT</p><h2>Orders to take care of.</h2><p className="section-intro">Every update is checked against the order's current version.</p></div></div>
 {orders?.length?<div className="seller-order-list">{orders.map(order=><article className="seller-order-card" key={order.id}><div className="seller-order-head"><div><span className="order-number">{order.order_number}</span><h3>{formatUGX(order.total_ugx)}</h3><small>{new Date(order.placed_at).toLocaleString("en-UG",{dateStyle:"medium",timeStyle:"short"})}</small></div><span className="status-pill">{order.status.replaceAll("_"," ")}</span></div><div className="seller-order-meta"><span>Payment: {order.payment_method.replaceAll("_"," ")}</span><span>Net: {formatUGX(order.vendor_net_ugx)}</span>{order.discreet_packaging&&<span>Discreet packaging requested</span>}</div><VendorOrderActions orderId={order.id} status={order.status} version={order.version}/></article>)}</div>:<EmptyState className="catalogue-empty" icon={<Package size={28}/>} title="No orders to fulfil yet." description="New orders will appear here when customers buy your published products." action={{label:"View products",href:"/shop/products",variant:"outline"}}/>}
 </div></div>;
}