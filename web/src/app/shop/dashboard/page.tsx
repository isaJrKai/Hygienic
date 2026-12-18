import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {privateApi} from "@/lib/private-api";
import {formatUGX} from "@/lib/format";
import {ArrowUpRight,Clock3,Store} from "lucide-react";
import {ButtonLink} from "@/components/ui/button";
import {EmptyState} from "@/components/ui/empty-state";
import {WorkspaceNavigation} from "@/components/workspace-navigation";
export const metadata:Metadata={title:"Shop dashboard"};
export const dynamic="force-dynamic";
type Vendor={vendor_id:string;name:string;status:string;active_products:number;orders_to_fulfil:number;orders_in_transit:number;low_stock_variants:number;payable_balance_ugx:number};
export default async function ShopDashboard(){
 const supabase=await createClient();const {data}=await supabase.auth.getClaims();if(!data?.claims)redirect("/sign-in?next=%2Fshop%2Fdashboard");
 const vendor=await privateApi<Vendor>("/v1/vendor");
 if(!vendor)return <div className="shell page-shell"><div className="discover-heading"><div><p className="eyebrow">YOUR BUSINESS</p><h1>Shop workspace.</h1><p>We couldn't find an active shop linked to this account yet.</p></div></div><EmptyState className="catalogue-empty" icon={<Store size={28}/>} title="Start with your shop application." description="Your business details are reviewed before you can manage a catalogue." action={{label:"Register your shop",href:"/shop/register"}}/></div>;
 return <div className="shell page-shell workspace-layout"><WorkspaceNavigation area="shop" active="overview"/><div className="workspace-main">
 <div className="workspace-welcome"><div><p className="eyebrow">YOUR BUSINESS</p><h1>{vendor.name}</h1><p>Shop workspace · <span className="scope-label">{vendor.status.replaceAll("_"," ")}</span></p></div><ButtonLink href="/shop/products/new">Add a product</ButtonLink></div>
 {vendor.status!=="approved"&&<div className="soft-empty"><span><Clock3 size={20}/></span><div><strong>Your shop is under review.</strong><p>You can prepare your catalogue, but products remain unavailable to customers until approval.</p></div></div>}
 <div className="stat-grid"><article><span>ACTIVE PRODUCTS</span><strong>{vendor.active_products}</strong><small>Published in your catalogue</small></article><article><span>TO FULFIL</span><strong>{vendor.orders_to_fulfil}</strong><small>Orders awaiting action</small></article><article><span>IN TRANSIT</span><strong>{vendor.orders_in_transit}</strong><small>Orders being delivered</small></article><article><span>LOW STOCK</span><strong>{vendor.low_stock_variants}</strong><small>Variants needing attention</small></article></div>
 <div className="dashboard-action-grid"><Link href="/shop/products"><span>01</span><strong>Your products</strong><small>Manage your product catalogue and prices</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/shop/orders"><span>02</span><strong>Order fulfilment</strong><small>Prepare and dispatch customer orders</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/shop/products/new"><span>03</span><strong>Add a product</strong><small>List a product and its first variant</small><ArrowUpRight size={16} aria-hidden="true"/></Link></div>
 <section className="workspace-section"><div className="section-heading"><div><p className="eyebrow">YOUR SETTLEMENT</p><h2>Payable balance</h2></div><span className="result-count">Current balance</span></div><div className="balance-card"><strong>{formatUGX(vendor.payable_balance_ugx)}</strong><p>Payable amounts are calculated from recorded and settled orders. Payout destination changes require independent approval.</p><Link className="text-link" href="/shop/settings">Payout settings</Link></div></section>
 </div></div>;
}