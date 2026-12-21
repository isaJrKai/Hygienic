"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {Plus} from "lucide-react";
import {Button,IconButton} from "@/components/ui/button";
export function AddToCart({variantId,disabled=false,compact=false}:{variantId:string;disabled?:boolean;compact?:boolean}){
 const [busy,setBusy]=useState(false);const [message,setMessage]=useState("");const router=useRouter();
 async function add(){
  setBusy(true);setMessage("");
  try{
   const response=await fetch("/api/backend/v1/cart",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({variant_id:variantId,qty:1})});
   if(response.status===401){const next="/cart?add="+encodeURIComponent(variantId);router.push("/sign-in?next="+encodeURIComponent(next));return;}
   if(!response.ok){const body=await response.json().catch(()=>null);setMessage(body?.error?.message||"We couldn't add this item. Please try again.");return;}
   setMessage("Added to your bag");router.refresh();
  }catch{setMessage("Connection issue. Please try again.");}finally{setBusy(false);}
 }
 return <div className={"add-area"+(compact?" add-area-compact":"")}>{compact?<IconButton className="add-icon-button" label="Add to bag" icon={<Plus size={16}/>} loading={busy} loadingLabel={null} disabled={disabled} onClick={add}/>:<Button type="button" loading={busy} loadingLabel="Adding to bag" disabled={disabled} onClick={add}>Add to bag</Button>}{message&&<span className="add-feedback" role="status">{message}</span>}</div>;
}