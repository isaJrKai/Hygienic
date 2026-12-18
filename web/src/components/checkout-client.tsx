"use client";
import {useMemo,useState} from "react";
import {useRouter} from "next/navigation";
import {formatUGX} from "@/lib/format";
import {AddressForm} from "@/components/address-form";
import {CheckCircle2,House,Plus} from "lucide-react";
import {Button,ButtonLink} from "@/components/ui/button";
type Zone={id:string;name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Address={id:string;zone_id:string;label:string;recipient_name:string;recipient_phone_e164:string;landmark:string;street_detail?:string|null;is_default:boolean;zone_name:string;division:string;fee_ugx:number;cod_allowed:boolean};
type Cart={cart_id:string;subtotal_ugx:number;items:{variant_id:string;product_id:string;product_name:string;variant_label:string;price_ugx:number;qty:number;line_total_ugx:number;available_qty:number}[]};
type Quote={quote_id:string;expires_at:string;requires_human_confirmation:boolean;lines:{variant_id:string;product_name:string;variant_label:string;qty:number;unit_price_ugx:number;line_total_ugx:number}[];per_vendor:{vendor_id:string;vendor_name:string;subtotal_ugx:number;delivery_fee_ugx:number;total_ugx:number}[];grand_total_ugx:number};
type Order={order_id:string;order_number:string;vendor_id:string;total_ugx:number;status:string};
export function CheckoutClient({initialCart,initialAddresses,zones}:{initialCart:Cart;initialAddresses:Address[];zones:Zone[]}){
 const router=useRouter();
 const [addresses,setAddresses]=useState(initialAddresses);
 const [selected,setSelected]=useState(initialAddresses.find(a=>a.is_default)?.id||initialAddresses[0]?.id||"");
 const [addingAddress,setAddingAddress]=useState(initialAddresses.length===0);
 const [note,setNote]=useState("");
 const [quote,setQuote]=useState<Quote|null>(null);
 const [orders,setOrders]=useState<Order[]>([]);
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const address=addresses.find(a=>a.id===selected);
 const canUseCod=Boolean(address?.cod_allowed);
 const hasUnavailable=initialCart.items.some(i=>i.qty>i.available_qty);
 const totalItems=useMemo(()=>initialCart.items.reduce((n,item)=>n+item.qty,0),[initialCart.items]);
 function created(value:Address){
  setAddresses(p=>[value,...p]);setSelected(value.id);setAddingAddress(false);setQuote(null);setError("");
 }
 async function request(path:string,body:unknown,idempotent=false){
  const headers:Record<string,string>={"content-type":"application/json"};
  if(idempotent)headers["idempotency-key"]=crypto.randomUUID();
  const r=await fetch("/api/backend/"+path,{method:"POST",headers,body:JSON.stringify(body)});
  const b=await r.json().catch(()=>null);
  if(!r.ok)throw new Error(b?.error?.message||"The request could not be completed.");
  return b.data;
 }
 async function reviewOrder(){
  if(!address) return;
  setBusy(true);setError("");
  try{
   const value=await request("v1/quotes",{address_id:address.id,payment_method:"cash_on_delivery"},true) as Quote;
   setQuote(value);
  }catch(e){setError(e instanceof Error?e.message:"We couldn't prepare your order.");}
  finally{setBusy(false);}
 }
 async function placeOrder(){
  if(!quote||!address)return;
  setBusy(true);setError("");
  try{
   if(!address.recipient_phone_e164.startsWith("+"))throw new Error("Your saved phone number is not in international format. Update it before checkout.");
   await request("v1/quotes/"+encodeURIComponent(quote.quote_id)+"/confirm",{});
   const result=await request("v1/checkout",{quote_id:quote.quote_id,customer_note:note.trim()||null,discreet_packaging:true,payer_phone_e164:address.recipient_phone_e164},true) as {orders:Order[];message:string};
   setOrders(result.orders||[]);setQuote(null);router.refresh();
  }catch(e){setError(e instanceof Error?e.message:"We couldn't place your order. Your cart has not been cleared unless the server confirms checkout.");}
  finally{setBusy(false);}
 }
 if(orders.length)return <section className="checkout-success"><div className="empty-orbit"><CheckCircle2 size={32}/></div><p className="eyebrow">ORDER PLACED</p><h2>Your order is in good hands.</h2><p>Your order has been created with cash on delivery. Payment remains due when the order is delivered; it has not been marked as paid.</p><div className="checkout-order-list">{orders.map(o=><div key={o.order_id}><span>{o.order_number}</span><strong>{formatUGX(o.total_ugx)}</strong><small>{o.status.replaceAll("_"," ")}</small></div>)}</div><ButtonLink href="/account">View your account</ButtonLink></section>;
 return <div className="checkout-grid">
  <div className="checkout-main">
   <section className="checkout-section"><div className="checkout-section-title"><span>01</span><div><h2>Where should we deliver?</h2><p>Choose an address or add a new one.</p></div></div>
   {addresses.length>0&&!addingAddress&&<div className="saved-addresses">{addresses.map(a=><label className={"saved-address"+(selected===a.id?" selected":"")} key={a.id}><input type="radio" name="delivery-address" checked={selected===a.id} onChange={()=>{setSelected(a.id);setQuote(null);}}/><span><strong>{a.label}{a.is_default?" · Default":""}</strong><small>{a.recipient_name} · {a.recipient_phone_e164}</small><small>{a.landmark}{a.street_detail?", "+a.street_detail:""}</small><small>{a.zone_name}, {a.division} · {formatUGX(a.fee_ugx)} delivery</small></span><em>{a.cod_allowed?"Cash on delivery available":"Cash on delivery unavailable"}</em></label>)}</div>}
   {addingAddress?<AddressForm zones={zones} onCreated={created}/>:<Button type="button" variant="outline" startIcon={<Plus size={16}/>} onClick={()=>setAddingAddress(true)}>Add a new address</Button>}
   {addingAddress&&addresses.length>0&&<Button type="button" variant="quiet" onClick={()=>setAddingAddress(false)}>Choose a saved address instead</Button>}
   </section>
   <section className="checkout-section"><div className="checkout-section-title"><span>02</span><div><h2>Delivery and payment</h2><p>Only verified delivery options are shown.</p></div></div>
    {address?<div className="payment-choice"><span className="payment-choice-mark"><House size={18}/></span><div><strong>Cash on delivery</strong><small>{canUseCod?"Pay when the order reaches your address.":"This delivery area does not currently support cash on delivery."}</small></div><span className="status-pill">{canUseCod?"Available":"Unavailable"}</span></div>:<p className="care-muted">Choose a delivery address first.</p>}
    <label className="checkout-note-label">Note for the shop (optional)<textarea rows={3} maxLength={500} value={note} onChange={e=>setNote(e.target.value)} placeholder="Any useful delivery or order notes"/></label>
   </section>
   {quote&&<section className="checkout-section quote-review"><div className="checkout-section-title"><span>03</span><div><h2>Review your order.</h2><p>Your total reflects the selected items, delivery details and applicable fees.</p></div></div>
    {quote.lines.map((line,i)=><div className="quote-line" key={line.variant_id+"-"+i}><span>{line.product_name} · {line.variant_label} × {line.qty}</span><strong>{formatUGX(line.line_total_ugx)}</strong></div>)}
    <div className="vendor-quote-list">{quote.per_vendor.map(v=><div key={v.vendor_id}><strong>{v.vendor_name}</strong><span>Items {formatUGX(v.subtotal_ugx)}</span><span>Delivery {formatUGX(v.delivery_fee_ugx)}</span><strong>{formatUGX(v.total_ugx)}</strong></div>)}</div>
    <div className="grand-total"><span>Total</span><strong>{formatUGX(quote.grand_total_ugx)}</strong></div>
    <p className="care-muted">Quote expires {new Date(quote.expires_at).toLocaleString("en-UG",{dateStyle:"medium",timeStyle:"short",timeZone:"Africa/Kampala"})}. Confirming places the order. Payment remains due on delivery.</p>
    <Button className="button-wide" loading={busy} loadingLabel="Placing your order" onClick={placeOrder}>Confirm and place order</Button>
   </section>}
  </div>
  <aside className="checkout-sidebar"><p className="eyebrow">YOUR BAG</p><h2>{totalItems} {totalItems===1?"item":"items"}</h2>{initialCart.items.map(item=><div className="checkout-cart-item" key={item.variant_id}><span>{item.product_name} · {item.variant_label} × {item.qty}</span><strong>{formatUGX(item.line_total_ugx)}</strong></div>)}<div className="checkout-subtotal"><span>Subtotal</span><strong>{formatUGX(initialCart.subtotal_ugx)}</strong></div><p>Delivery is charged per approved shop and included in the quote before you confirm.</p>
  {!quote&&<Button className="button-wide" disabled={!address||!canUseCod||hasUnavailable} loading={busy} loadingLabel="Preparing quote" onClick={reviewOrder}>Review order</Button>}
  {hasUnavailable&&<p className="form-error">One or more items exceed available stock. Return to your bag and adjust quantities.</p>}
  {!canUseCod&&address&&<p className="form-error">Cash on delivery isn't available for this address. Choose a supported area when one is configured.</p>}
  {error&&<p className="form-error" role="alert">{error}</p>}
  </aside>
 </div>;
}