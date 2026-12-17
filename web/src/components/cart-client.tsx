"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
export function CartClient({variantId}:{variantId:string}){
 const [busy,setBusy]=useState(false);const router=useRouter();
 async function removeItem(){setBusy(true);try{const response=await fetch("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),{method:"DELETE"});if(response.ok)router.refresh();}finally{setBusy(false);}}
 return <button className="remove-item" type="button" onClick={removeItem} disabled={busy}>{busy?"Removing…":"Remove"}</button>;
}