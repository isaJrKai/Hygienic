"use client";
import {useState} from "react";
import {Minus,Plus} from "lucide-react";
import {Button} from "@/components/ui/button";
type Variant={id:string;sku:string;label:string;price_ugx:number;stock_qty:number;reserved_qty:number;low_stock_threshold:number;is_active:boolean};
export function VendorStockControl({initial}:{initial:Variant[]}){
 const [variants,setVariants]=useState(initial);const [amount,setAmount]=useState<Record<string,string>>({});const [reason,setReason]=useState<Record<string,string>>({});const [busy,setBusy]=useState<string>("");const [error,setError]=useState("");const [notice,setNotice]=useState("");
 async function adjust(v:Variant,sign:1|-1){
  const qty=Number(amount[v.id]||"1");if(!Number.isInteger(qty)||qty<1||qty>100000){setError("Enter a whole quantity between 1 and 100,000.");return;}
  const delta=qty*sign;const selectedReason=reason[v.id]||(sign===1?"restock":"adjustment");
  setBusy(v.id+":"+(sign===1?"add":"remove"));setError("");setNotice("");
  try{
   const r=await fetch("/api/backend/v1/vendor/variants/"+encodeURIComponent(v.id)+"/stock",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({delta,reason:selectedReason,note:null})});
   const b=await r.json().catch(()=>null);if(!r.ok)throw new Error(b?.error?.message||"The stock change was rejected.");
   setVariants(p=>p.map(x=>x.id===v.id?{...x,stock_qty:b.data.stock_qty,reserved_qty:b.data.reserved_qty}:x));
   setNotice("Stock updated for "+v.label+".");
   setAmount(p=>({...p,[v.id]:"1"}));
  }catch(e){setError(e instanceof Error?e.message:"Please try again.");}
  finally{setBusy("");}
 }
 return <div className="variant-inventory-list">{variants.map(v=><article className="variant-inventory-row" key={v.id}>
  <div className="variant-inventory-description"><strong>{v.label}</strong><small>SKU {v.sku} · {v.is_active?"Active":"Inactive"}</small><span>{v.stock_qty-v.reserved_qty} available · {v.reserved_qty} reserved</span>{v.stock_qty-v.reserved_qty<=v.low_stock_threshold&&<em>Low stock</em>}</div>
  <div className="variant-stock-actions"><label>Adjustment<input aria-label={"Stock adjustment for "+v.label} type="number" min="1" max="100000" step="1" value={amount[v.id]??"1"} onChange={e=>setAmount(p=>({...p,[v.id]:e.target.value}))}/></label><label>Reason<select value={reason[v.id]??"restock"} onChange={e=>setReason(p=>({...p,[v.id]:e.target.value}))}><option value="restock">Restock</option><option value="adjustment">Correction</option><option value="damage">Damaged</option><option value="expired">Expired</option><option value="return">Return</option></select></label><Button type="button" variant="outline" startIcon={<Plus size={15}/>} loading={busy===v.id+":add"} disabled={Boolean(busy)&&busy.startsWith(v.id+":")&&busy!==v.id+":add"} onClick={()=>adjust(v,1)}>Add stock</Button><Button type="button" variant="quiet" startIcon={<Minus size={15}/>} loading={busy===v.id+":remove"} disabled={Boolean(busy)&&busy.startsWith(v.id+":")&&busy!==v.id+":remove"} onClick={()=>adjust(v,-1)}>Remove stock</Button></div>
 </article>)}
 {error&&<p className="form-error" role="alert">{error}</p>}{notice&&<p className="form-notice" role="status">{notice}</p>}
 <p className="privacy-note">Reserved stock is protected. The server will not let a stock reduction go below units already reserved for customer orders.</p>
 </div>;
}