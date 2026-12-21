"use client";
import {useEffect,useRef,useState} from "react";
import {useRouter} from "next/navigation";
import {Minus,Plus} from "lucide-react";
import {Button} from "@/components/ui/button";

type ApiError={error?:{message?:string}};

export function PendingCartAdd({variantId}:{variantId:string|null}){
 const attempted=useRef(false);const [message,setMessage]=useState("");
 const router=useRouter();
 useEffect(()=>{
  if(!variantId||attempted.current)return;
  attempted.current=true;
  // Remove the one-time intent from the address bar before making the write.
  // A refresh must never add the same product a second time.
  window.history.replaceState(window.history.state,"","/cart");
  setMessage("Adding your selected item…");
  void (async()=>{
   try{
    const response=await fetch("/api/backend/v1/cart",{
     method:"POST",headers:{"content-type":"application/json"},
     body:JSON.stringify({variant_id:variantId,qty:1})
    });
    const body=await response.json().catch(()=>null) as ApiError|null;
    if(response.status===401){
     const next="/cart?add="+encodeURIComponent(variantId);
     router.push("/sign-in?next="+encodeURIComponent(next));
     return;
    }
    if(!response.ok)throw new Error(body?.error?.message||"We couldn't add this item. Please try again.");
    setMessage("Your selected item was added to the bag.");
    router.refresh();
   }catch(error){
    setMessage(error instanceof Error?error.message:"We couldn't add this item. Please try again.");
   }
  })();
 },[variantId,router]);
 return message?<p className="cart-pending-message" role="status">{message}</p>:null;
}

export function CartClient({variantId,qty,availableQty}:{variantId:string;qty:number;availableQty:number}){
 const [busy,setBusy]=useState(false);const [error,setError]=useState("");const router=useRouter();
 async function mutate(url:string,method:"POST"|"DELETE",body?:{qty:number}){
  setBusy(true);setError("");
  try{
   const response=await fetch(url,{
    method,headers:body?{"content-type":"application/json"}:undefined,
    body:body?JSON.stringify(body):undefined
   });
   const payload=await response.json().catch(()=>null) as ApiError|null;
   if(!response.ok)throw new Error(payload?.error?.message||"We couldn't update your bag. Please try again.");
   router.refresh();
  }catch(err){
   setError(err instanceof Error?err.message:"We couldn't update your bag. Please try again.");
  }finally{setBusy(false);}
 }
 function setQuantity(nextQty:number){
  if(nextQty<1||nextQty>50||nextQty>availableQty)return;
  void mutate("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),"POST",{qty:nextQty});
 }
 function removeItem(){
  void mutate("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),"DELETE");
 }
 return <div className="cart-item-actions">
  <div className="cart-quantity-control" aria-label={"Quantity: "+qty}>
   <Button type="button" size="sm" variant="outline" className="cart-quantity-step" aria-label="Decrease quantity" disabled={busy||qty<=1} onClick={()=>setQuantity(qty-1)}><Minus size={13}/></Button>
   <span className="cart-quantity-value" aria-live="polite">{qty}</span>
   <Button type="button" size="sm" variant="outline" className="cart-quantity-step" aria-label="Increase quantity" disabled={busy||qty>=availableQty||qty>=50} onClick={()=>setQuantity(qty+1)}><Plus size={13}/></Button>
  </div>
  <Button type="button" size="sm" variant="quiet" className="cart-remove-button" disabled={busy} loading={busy} loadingLabel="Updating" onClick={removeItem}>Remove</Button>
  {error&&<p className="cart-item-error" role="alert">{error}</p>}
 </div>;
}
