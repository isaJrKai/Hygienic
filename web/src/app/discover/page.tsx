import type {Metadata} from "next";
import Link from "next/link";
import {ArrowUpRight,PackageOpen,Search} from "lucide-react";
import {Button} from "@/components/ui/button";
import {getCategories,getDomains,searchProducts} from "@/lib/api";
import {ProductCard} from "@/components/product-card";
export const metadata:Metadata={title:"Shop everyday care"};
type Props={searchParams:Promise<{q?:string;domain?:string;category?:string}>};
export default async function DiscoverPage({searchParams}:Props){
 const params=await searchParams;
 const [domains,categories,products]=await Promise.all([getDomains(),getCategories(params.domain),searchProducts({q:params.q,domain:params.domain,category:params.category,limit:48})]);
 const selected=domains.find(d=>d.slug===params.domain);
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><span>Shop</span></div>
 <div className="discover-heading"><div><p className="eyebrow">THE HYGIENIC MARKETPLACE</p><h1>{selected?.name||"Shop everyday care."}</h1><p>Good essentials for every routine, all in one considered place.</p></div><span className="result-count">{products.length} {products.length===1?"product":"products"}</span></div>
 <form className="search-form" action="/discover" role="search"><Search size={18} aria-hidden="true"/><label className="sr-only" htmlFor="shop-search">Search products</label><input id="shop-search" name="q" defaultValue={params.q} placeholder="Search products, brands and care…"/><Button type="submit">Search</Button></form>
 <div className="discover-layout"><aside className="filter-sidebar"><h2>Explore</h2><Link className={!params.domain?"filter-active":""} href="/discover">All care</Link>{domains.map(d=><Link key={d.id} className={params.domain===d.slug?"filter-active":""} href={"/discover?domain="+d.slug}>{d.name}</Link>)}{categories.length>0&&<><div className="filter-divider"/><h2>Categories</h2>{categories.map(c=><Link key={c.id} className={params.category===c.slug?"filter-active":""} href={"/discover?domain="+(params.domain||"")+"&category="+c.slug}>{c.name}</Link>)}</>}</aside>
 <div className="discover-results">{params.q&&<p className="search-summary">Showing results for <strong>“{params.q}”</strong></p>}
 {products.length?<div className="product-grid">{products.map(item=><ProductCard key={item.product_id} product={item}/>)}</div>:<div className="catalogue-empty compact-empty"><div className="empty-orbit"><PackageOpen size={28}/></div><div><p className="eyebrow">NOTHING ON THE SHELF JUST YET</p><h3>{params.q?"No matches this time.":"We're making space for good things."}</h3><p>{params.q?"Try another search or explore a different care category.":"Approved local shops will appear here as they publish their real products and stock."}</p><Link className="button button-outline" href="/shop">Join as a shop partner</Link></div></div>}</div></div></div>;
}