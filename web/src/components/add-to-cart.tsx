"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
export function AddToCart({variantId,disabled=false,compact=false}:{variantId:string;disabled?:boolean;compact?:boolean}){
 const [busy,setBusy]=useState(false);const [message,setMessage]=useState("");const router=useRouter();
 async function add(){
  setBusy(true);setMessage("");
  try{
   const response=await fetch("/api/backend/v1/cart",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({variant_id:variantId,qty:1})});
   if(response.status===401){router.push("/sign-in?next=%2Fcart");return;}
   if(!response.ok){const body=await response.json().catch(()=>null);setMessage(body?.error?.message||"We couldn't add this item. Please try again.");return;}
   setMessage("Added to your bag");router.refresh();
  }catch{setMessage("Connection issue. Please try again.");}finally{setBusy(false);}
 }
 return <div className={"add-area"+(compact?" add-area-compact":"")}><button className={compact?"add-icon-button":"button button-primary"} onClick={add} disabled={disabled||busy} type="button" aria-label="Add to bag">{busy?"…":compact?<><span aria-hidden="true">＋</span><span className="sr-only">Add to bag</span></>:"Add to bag"}</button>{message&&<span className="add-feedback" role="status">{message}</span>}</div>;
}