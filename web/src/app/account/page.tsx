import type {Metadata} from "next";
import Link from "next/link";
import {redirect} from "next/navigation";
import {createClient} from "@/lib/supabase/server";
import {SignOut} from "@/components/sign-out";
import {formatUGX} from "@/lib/format";
import {ArrowUpRight,Clock3,ShoppingBag} from "lucide-react";
import {EmptyState} from "@/components/ui/empty-state";
import {privateApi} from "@/lib/private-api";
export const metadata:Metadata={title:"Your account"};
export const dynamic="force-dynamic";
type Order={id:string;order_number:string;vendor_name:string;status:string;payment_method:string;total_ugx:number;placed_at:string};
export default async function AccountPage(){
 const supabase=await createClient();const {data:claims}=await supabase.auth.getClaims();if(!claims?.claims)redirect("/sign-in?next=%2Faccount");
 const {data:session}=await supabase.auth.getSession();
 const [vendor,specialist]=await Promise.all([
  privateApi<{vendor_id:string}>("/v1/vendor"),
  privateApi<{specialist_id:string}>("/v1/specialist")
 ]);
 let orders:Order[]=[];let unavailable=false;
 if(session.session?.access_token){try{const base=(process.env.HYG_API_BASE_URL||"https://hygienic-marketplace.onrender.com").replace(/\/$/,"");const response=await fetch(base+"/v1/orders?limit=20&offset=0",{headers:{authorization:"Bearer "+session.session.access_token,accept:"application/json"},cache:"no-store"});if(response.ok){const body=await response.json();orders=body.data??[];}else unavailable=true;}catch{unavailable=true;}}
 const email=typeof claims.claims.email==="string"?claims.claims.email:"Hygienic member";
 return <div className="shell page-shell account-page"><div className="account-welcome"><div><p className="eyebrow">YOUR ACCOUNT</p><h1>Welcome back.</h1><p>{email}</p></div><SignOut/></div>
 <div className="account-quicklinks"><Link href="/cart"><span>01</span><strong>Your bag</strong><small>Pick up where you left off</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/discover"><span>02</span><strong>Explore care</strong><small>Find your everyday essentials</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/specialists"><span>03</span><strong>Specialist care</strong><small>Find considered guidance</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/account/addresses"><span>04</span><strong>Delivery addresses</strong><small>Manage your saved locations</small><ArrowUpRight size={16} aria-hidden="true"/></Link><Link href="/account/consultations"><span>05</span><strong>Consultations</strong><small>Your private appointments</small><ArrowUpRight size={16} aria-hidden="true"/></Link>
 {vendor&&<Link href="/shop/dashboard"><span>06</span><strong>Shop workspace</strong><small>Manage products, stock and orders</small><ArrowUpRight size={16} aria-hidden="true"/></Link>}
 {specialist&&<Link href="/specialist/dashboard"><span>07</span><strong>Professional workspace</strong><small>Manage services and appointments</small><ArrowUpRight size={16} aria-hidden="true"/></Link>}
 </div>
 <section className="account-orders"><div className="section-heading"><div><p className="eyebrow">YOUR PURCHASES</p><h2>Order history</h2></div><Link className="text-link" href="/discover">Keep exploring</Link></div>
 {unavailable?<div className="soft-empty"><span><Clock3 size={20}/></span><div><strong>Your order history is temporarily unavailable.</strong><p>We're having trouble reaching the order service. Your account is still signed in.</p></div></div>:orders.length?<div className="order-list">{orders.map(o=><article className="order-row" key={o.id}><div><span className="order-number">{o.order_number}</span><strong>{o.vendor_name}</strong><small>{new Date(o.placed_at).toLocaleDateString("en-UG",{day:"numeric",month:"short",year:"numeric"})}</small></div><span className="status-pill">{o.status.replaceAll("_"," ")}</span><strong>{formatUGX(o.total_ugx)}</strong></article>)}</div>:<EmptyState className="catalogue-empty compact-empty" icon={<ShoppingBag size={28}/>} title="No orders just yet." description="Your purchases will appear here. Explore the marketplace to find everyday essentials." action={{label:"Explore the marketplace",href:"/discover"}}/>}</section></div>;
}