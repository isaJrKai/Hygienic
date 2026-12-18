"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {Minus,Plus,Trash2} from "lucide-react";

export function CartClient({variantId,qty,availableQty}:{variantId:string;qty:number;availableQty:number}){
 const [busy,setBusy]=useState(false);
 const [error,setError]=useState("");
 const router=useRouter();
 const maximum=Math.min(50,Math.max(1,availableQty));
 async function updateQuantity(nextQty:number){
  if(nextQty<1||nextQty>maximum||busy)return;
  setBusy(true);setError("");
  try{
   const response=await fetch("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),{
    method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({qty:nextQty})
   });
   const body=await response.json().catch(()=>null);
   if(!response.ok)throw new Error(body?.error?.message||"The quantity could not be updated.");
   router.refresh();
  }catch(cause){setError(cause instanceof Error?cause.message:"Please try again.");}
  finally{setBusy(false);}
 }
 async function removeItem(){
  if(busy)return;
  setBusy(true);setError("");
  try{
   const response=await fetch("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),{method:"DELETE"});
   const body=await response.json().catch(()=>null);
   if(!response.ok)throw new Error(body?.error?.message||"This item could not be removed.");
   router.refresh();
  }catch(cause){setError(cause instanceof Error?cause.message:"Please try again.");}
  finally{setBusy(false);}
 }
 return <div className="cart-client">
  <div className="cart-quantity-control" aria-label="Change item quantity">
   <button type="button" aria-label="Decrease quantity" disabled={busy||qty<=1} onClick={()=>updateQuantity(qty-1)}><Minus size={15}/></button>
   <output aria-live="polite" aria-label={"Quantity "+qty}>{qty}</output>
   <button type="button" aria-label="Increase quantity" disabled={busy||qty>=maximum} onClick={()=>updateQuantity(qty+1)}><Plus size={15}/></button>
   <button type="button" className="remove-item" disabled={busy} onClick={removeItem}><Trash2 size={14}/><span>{busy?"Updating":"Remove"}</span></button>
  </div>
  {error&&<p className="form-error" role="alert">{error}</p>}
 </div>;
}
