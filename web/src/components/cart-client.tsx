"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {Button} from "@/components/ui/button";
export function CartClient({variantId}:{variantId:string}){
 const [busy,setBusy]=useState(false);const router=useRouter();
 async function removeItem(){setBusy(true);try{const response=await fetch("/api/backend/v1/cart/items/"+encodeURIComponent(variantId),{method:"DELETE"});if(response.ok)router.refresh();}finally{setBusy(false);}}
 return <Button type="button" size="sm" variant="quiet" loading={busy} loadingLabel="Removing item" onClick={removeItem}>Remove</Button>;
}