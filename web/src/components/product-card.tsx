import Link from "next/link";
import type {ProductCardData} from "@/lib/api";
import {formatUGX,productImageUrl} from "@/lib/format";
import {AddToCart} from "@/components/add-to-cart";
export function ProductCard({product}:{product:ProductCardData}){
 const image=productImageUrl(product.image_key);
 return <article className="product-card"><Link className="product-image-wrap" href={"/product/"+product.product_id} aria-label={"View product: "+product.name}>
 {image?<img className="product-image" src={image} alt={product.name} loading="lazy"/>:<div className="product-image-empty"><span>H</span><small>Hygienic essentials</small></div>}
 {product.available_qty<1&&<span className="stock-flag">Currently unavailable</span>}</Link>
 <div className="product-card-info"><p className="product-brand">{product.brand||product.vendor_name}</p><Link className="product-name" href={"/product/"+product.product_id}>{product.name}</Link>
 <div className="product-price-row"><strong>{formatUGX(product.price_ugx)}</strong>{product.compare_at_ugx&&product.compare_at_ugx>product.price_ugx?<del>{formatUGX(product.compare_at_ugx)}</del>:null}</div>
 <div className="product-card-bottom"><span>{product.vendor_name}</span><AddToCart variantId={product.variant_id} disabled={product.available_qty<1} compact/></div></div></article>;
}