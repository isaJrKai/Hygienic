"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {slugify} from "@/lib/format";
type Category={id:string;name:string};
export function VendorProductForm({categories}:{categories:Category[]}){
 const router=useRouter();const [busy,setBusy]=useState(false);const [error,setError]=useState("");
 const [form,setForm]=useState({category_id:"",name:"",slug:"",brand:"",description:"",ingredients:"",usage_notes:"",sku:"",variant_label:"Standard",price_ugx:"",stock_qty:"0",low_stock_threshold:"3"});
 function set(key:keyof typeof form,value:string){setForm(prev=>({...prev,[key]:value}));}
 async function request(path:string,method:string,body:unknown){const r=await fetch("/api/backend/"+path,{method,headers:{"content-type":"application/json"},body:JSON.stringify(body)});const data=await r.json().catch(()=>null);if(!r.ok)throw new Error(data?.error?.message||"The request could not be completed.");return data.data;}
 async function submit(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();setBusy(true);setError("");
  try{
   if(!form.category_id)throw new Error("Choose a product category.");
   const product=await request("v1/vendor/products","POST",{category_id:form.category_id,name:form.name,slug:form.slug||slugify(form.name),brand:form.brand||null,description:form.description||null,ingredients:form.ingredients||null,usage_notes:form.usage_notes||null,attributes:{},agent_visible:true});
   await request("v1/vendor/products/"+product.id+"/variants","POST",{sku:form.sku,label:form.variant_label,price_ugx:Number(form.price_ugx),compare_at_ugx:null,stock_qty:Number(form.stock_qty),low_stock_threshold:Number(form.low_stock_threshold),is_active:true});
   await request("v1/vendor/products/"+product.id+"/status","PATCH",{status:"pending_review"});
   router.replace("/shop/products");router.refresh();
  }catch(e){setError(e instanceof Error?e.message:"Please check your details and try again.");}finally{setBusy(false);}
 }
 return <form className="partner-form" onSubmit={submit}>
 <div className="form-section-heading"><span>01</span><div><h2>Product information</h2><p>Use the name and description customers will recognise.</p></div></div>
 <div className="form-grid"><label>Product name<input required minLength={2} maxLength={140} value={form.name} onChange={e=>{set("name",e.target.value);if(!form.slug)set("slug",slugify(e.target.value));}}/></label><label>Brand<input maxLength={80} value={form.brand} onChange={e=>set("brand",e.target.value)}/></label><label>Category<select required value={form.category_id} onChange={e=>set("category_id",e.target.value)}><option value="">Choose a category</option>{categories.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select></label><label>Product slug<input required minLength={3} maxLength={60} value={form.slug} onChange={e=>set("slug",slugify(e.target.value))}/></label><label className="span-two">Description<textarea rows={3} maxLength={5000} value={form.description} onChange={e=>set("description",e.target.value)}/></label><label className="span-two">Ingredients / materials<textarea rows={3} maxLength={3000} value={form.ingredients} onChange={e=>set("ingredients",e.target.value)}/></label><label className="span-two">Directions for use<textarea rows={3} maxLength={2000} value={form.usage_notes} onChange={e=>set("usage_notes",e.target.value)}/></label></div>
 <div className="form-section-heading"><span>02</span><div><h2>First option and stock</h2><p>Set a clear pack size, selling price and opening stock.</p></div></div>
 <div className="form-grid"><label>SKU<input required maxLength={64} value={form.sku} onChange={e=>set("sku",e.target.value.trim())}/></label><label>Pack size / option<input required maxLength={80} value={form.variant_label} onChange={e=>set("variant_label",e.target.value)}/></label><label>Price (UGX)<input required type="number" min="100" max="50000000" step="1" value={form.price_ugx} onChange={e=>set("price_ugx",e.target.value)}/></label><label>Opening stock<input required type="number" min="0" max="1000000" step="1" value={form.stock_qty} onChange={e=>set("stock_qty",e.target.value)}/></label><label>Low-stock alert at<input required type="number" min="0" max="10000" step="1" value={form.low_stock_threshold} onChange={e=>set("low_stock_threshold",e.target.value)}/></label></div>
 <div className="form-review-note"><strong>Before publication</strong><p>Product photos are not part of this step yet. Your details and stock are submitted for review; the product will not appear publicly until approval.</p></div>
 {error&&<p className="form-error" role="alert">{error}</p>}<div className="partner-form-submit"><p>Prices and stock are validated and stored by the Rust commerce API.</p><button className="button button-primary" disabled={busy||categories.length===0}>{busy?"Creating product…":"Create and submit for review"}</button></div>
 </form>;
}