import type {Metadata} from "next";
import Link from "next/link";
import {notFound} from "next/navigation";
import {getProduct} from "@/lib/api";
import {formatUGX,productImageUrl} from "@/lib/format";
import {AddToCart} from "@/components/add-to-cart";
import {MessageCircle} from "lucide-react";
type Props={params:Promise<{id:string}>};
export async function generateMetadata({params}:Props):Promise<Metadata>{const {id}=await params;const product=await getProduct(id);return{title:product?.name||"Product",description:product?.description||"Discover everyday care on Hygienic."};}
export default async function ProductPage({params}:Props){
 const {id}=await params;const product=await getProduct(id);if(!product)notFound();
 const hero=product.images[0];const image=productImageUrl(hero?.object_key);
 return <div className="shell page-shell"><div className="breadcrumbs"><Link href="/">Home</Link><span>/</span><Link href={"/discover?domain="+product.domain_slug}>{product.domain_slug.replaceAll("-"," ")}</Link><span>/</span><span>{product.name}</span></div>
 <div className="product-detail-layout"><div className="detail-gallery"><div className="detail-main-image">{image?<img src={image} alt={hero?.alt_text||product.name}/>:<div className="product-image-empty detail-placeholder"><span>H</span><small>Hygienic essentials</small></div>}</div><div className="image-caption">A little care, thoughtfully chosen.</div></div>
 <div className="product-detail-copy"><p className="eyebrow">{product.category_slug.replaceAll("-"," ")}</p><p className="product-detail-brand">{product.brand||product.vendor_name}</p><h1>{product.name}</h1><p className="detail-seller">Sold by <strong>{product.vendor_name}</strong></p>{product.description&&<p className="detail-description">{product.description}</p>}
 <div className="variant-detail-list"><h2>Choose an option</h2>{product.variants.map(v=><div className="variant-detail" key={v.id}><div><strong>{v.label}</strong><span>{v.available_qty>0?"In stock":"Currently unavailable"}</span></div><strong>{formatUGX(v.price_ugx)}</strong>{v.is_active&&v.available_qty>0?<AddToCart variantId={v.id} compact/>:<span className="out-of-stock">Unavailable</span>}</div>)}</div>
 {product.ingredients&&<details className="product-disclosure"><summary>Ingredients</summary><p>{product.ingredients}</p></details>}{product.usage_notes&&<details className="product-disclosure"><summary>How to use</summary><p>{product.usage_notes}</p></details>}
 <div className="product-care-note"><span><MessageCircle size={18}/></span><p>Have a question about whether this product is right for you? <Link href="/specialists">Find a specialist</Link>.</p></div></div></div></div>;
}