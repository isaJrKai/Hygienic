"use client";
import {useState} from "react";
import {useRouter} from "next/navigation";
import {slugify} from "@/lib/format";
import {createClient} from "@/lib/supabase/client";
import {Button} from "@/components/ui/button";
type Category={id:string;name:string};
type CreatedProduct={id:string};
async function prepareProductImage(file:File):Promise<{blob:Blob;width:number;height:number}>{
 const bitmap=await createImageBitmap(file);
 const scale=Math.min(1,2000/Math.max(bitmap.width,bitmap.height));
 const width=Math.max(1,Math.round(bitmap.width*scale));const height=Math.max(1,Math.round(bitmap.height*scale));
 const canvas=document.createElement("canvas");canvas.width=width;canvas.height=height;
 const context=canvas.getContext("2d");if(!context)throw new Error("Your browser could not prepare this image.");
 context.drawImage(bitmap,0,0,width,height);bitmap.close();
 const encode=(quality:number)=>new Promise<Blob>((resolve,reject)=>canvas.toBlob(blob=>blob?resolve(blob):reject(new Error("Image conversion failed.")),"image/webp",quality));
 let blob=await encode(.84);if(blob.size>2_097_152)blob=await encode(.68);
 if(blob.size>2_097_152)throw new Error("This image is still larger than 2 MB after compression. Choose a smaller image.");
 return{blob,width,height};
}
export function VendorProductForm({categories,vendorId}:{categories:Category[];vendorId:string}){
 const router=useRouter();const [busy,setBusy]=useState(false);const [error,setError]=useState("");const [done,setDone]=useState("");
 const [image,setImage]=useState<File|null>(null);const [created,setCreated]=useState<CreatedProduct|null>(null);const [variantCreated,setVariantCreated]=useState(false);
 const [form,setForm]=useState({category_id:"",name:"",slug:"",brand:"",description:"",ingredients:"",usage_notes:"",sku:"",variant_label:"Standard",price_ugx:"",stock_qty:"0",low_stock_threshold:"3"});
 function set(key:keyof typeof form,value:string){setForm(prev=>({...prev,[key]:value}));}
 async function request(path:string,method:string,body:unknown){
  const r=await fetch("/api/backend/"+path,{method,headers:{"content-type":"application/json","x-hygienic-vendor-id":vendorId},body:JSON.stringify(body)});
  const data=await r.json().catch(()=>null);if(!r.ok)throw new Error(data?.error?.message||"The request could not be completed.");return data.data;
 }
 async function hasFirstVariant(productId:string,sku:string):Promise<boolean>{
  const r=await fetch("/api/backend/v1/vendor/products",{headers:{accept:"application/json","x-hygienic-vendor-id":vendorId},cache:"no-store"});
  const body=await r.json().catch(()=>null);
  if(!r.ok)throw new Error(body?.error?.message||"The saved product could not be checked. Please retry.");
  const products=body?.data as Array<{id:string;variants?:Array<{sku:string}>}>|undefined;
  if(!Array.isArray(products))throw new Error("The saved product could not be checked. Please retry.");
  const savedProduct=products.find(item=>item.id===productId);
  return Boolean(savedProduct?.variants?.some(variant=>variant.sku===sku));
 }
 async function uploadImage(productId:string){
  if(!image)return;
  const prepared=await prepareProductImage(image);
  const objectKey="vendors/"+vendorId+"/products/"+productId+"/"+crypto.randomUUID()+".webp";
  const supabase=createClient();
  const {error:storageError}=await supabase.storage.from("product-media").upload(objectKey,prepared.blob,{cacheControl:"3600",contentType:"image/webp",upsert:false});
  if(storageError)throw new Error("The photo could not be uploaded. Please choose another image or try again.");
  try{
   await request("v1/vendor/products/"+productId+"/images","POST",{object_key:objectKey,alt_text:(form.name+" product photo").slice(0,200),width_px:prepared.width,height_px:prepared.height,bytes:prepared.blob.size,sort_order:0});
  }catch(err){
   await supabase.storage.from("product-media").remove([objectKey]);
   throw err;
  }
 }
 async function submit(event:React.FormEvent<HTMLFormElement>){
  event.preventDefault();setBusy(true);setError("");setDone("");
  try{
   let productId=created?.id;
   const productAlreadyCreated=Boolean(productId);
   if(!productId){
    if(!form.category_id)throw new Error("Choose a product category.");
    const product=await request("v1/vendor/products","POST",{category_id:form.category_id,name:form.name,slug:form.slug||slugify(form.name),brand:form.brand||null,description:form.description||null,ingredients:form.ingredients||null,usage_notes:form.usage_notes||null,attributes:{},agent_visible:true}) as {id:string};
    productId=product.id;
    setCreated({id:productId});
   }
   if(!productId)throw new Error("The product could not be saved. Please retry.");
   if(!variantCreated){
    const variantAlreadySaved=productAlreadyCreated?await hasFirstVariant(productId,form.sku):false;
    if(!variantAlreadySaved)await request("v1/vendor/products/"+productId+"/variants","POST",{sku:form.sku,label:form.variant_label,price_ugx:Number(form.price_ugx),compare_at_ugx:null,stock_qty:Number(form.stock_qty),low_stock_threshold:Number(form.low_stock_threshold),is_active:true});
    setVariantCreated(true);
   }
   if(image)await uploadImage(productId);
   await request("v1/vendor/products/"+productId+"/status","PATCH",{status:"pending_review"});
   setDone("Product submitted for review.");
   router.replace("/shop/products");router.refresh();
  }catch(e){
   setError(e instanceof Error?e.message:"Please check your details and try again.");
  }finally{setBusy(false);}
 }
 async function submitWithoutImage(){
  if(!created)return;setBusy(true);setError("");
  try{const hasVariant=variantCreated||await hasFirstVariant(created.id,form.sku);if(!hasVariant)throw new Error("Your first option has not been saved yet. Retry it before submitting the product.");setVariantCreated(true);await request("v1/vendor/products/"+created.id+"/status","PATCH",{status:"pending_review"});router.replace("/shop/products");router.refresh();}
  catch(e){setError(e instanceof Error?e.message:"Product could not be submitted.");}
  finally{setBusy(false);}
 }
 return <form className="partner-form" onSubmit={submit}>
 <div className="form-section-heading"><span>01</span><div><h2>Product information</h2><p>Use the name and description customers will recognise.</p></div></div>
 <div className="form-grid"><label>Product name<input required minLength={2} maxLength={140} disabled={Boolean(created)} value={form.name} onChange={e=>{set("name",e.target.value);if(!form.slug)set("slug",slugify(e.target.value));}}/></label><label>Brand<input maxLength={80} disabled={Boolean(created)} value={form.brand} onChange={e=>set("brand",e.target.value)}/></label><label>Category<select required disabled={Boolean(created)} value={form.category_id} onChange={e=>set("category_id",e.target.value)}><option value="">Choose a category</option>{categories.map(c=><option key={c.id} value={c.id}>{c.name}</option>)}</select></label><label>Product slug<input required minLength={3} maxLength={60} disabled={Boolean(created)} value={form.slug} onChange={e=>set("slug",slugify(e.target.value))}/></label><label className="span-two">Description<textarea rows={3} maxLength={5000} disabled={Boolean(created)} value={form.description} onChange={e=>set("description",e.target.value)}/></label><label className="span-two">Ingredients / materials<textarea rows={3} maxLength={3000} disabled={Boolean(created)} value={form.ingredients} onChange={e=>set("ingredients",e.target.value)}/></label><label className="span-two">Directions for use<textarea rows={3} maxLength={2000} disabled={Boolean(created)} value={form.usage_notes} onChange={e=>set("usage_notes",e.target.value)}/></label></div>
 <div className="form-section-heading"><span>02</span><div><h2>First option and stock</h2><p>Set a clear pack size, selling price and opening stock.</p></div></div>
 <div className="form-grid"><label>SKU<input required maxLength={64} disabled={Boolean(created)} value={form.sku} onChange={e=>set("sku",e.target.value.trim())}/></label><label>Pack size / option<input required maxLength={80} disabled={Boolean(created)} value={form.variant_label} onChange={e=>set("variant_label",e.target.value)}/></label><label>Price (UGX)<input required type="number" min="100" max="50000000" step="1" disabled={Boolean(created)} value={form.price_ugx} onChange={e=>set("price_ugx",e.target.value)}/></label><label>Opening stock<input required type="number" min="0" max="1000000" step="1" disabled={Boolean(created)} value={form.stock_qty} onChange={e=>set("stock_qty",e.target.value)}/></label><label>Low-stock alert at<input required type="number" min="0" max="10000" step="1" disabled={Boolean(created)} value={form.low_stock_threshold} onChange={e=>set("low_stock_threshold",e.target.value)}/></label></div>
 <div className="form-section-heading"><span>03</span><div><h2>Product photo</h2><p>One clear product image helps customers recognise the item.</p></div></div>
 <div className="image-upload-field"><label htmlFor="product-photo">Product photo (optional)</label><input id="product-photo" type="file" accept="image/jpeg,image/png,image/webp" disabled={Boolean(created)} onChange={e=>setImage(e.target.files?.[0]||null)}/><small>JPEG, PNG or WebP. Images are resized and compressed to WebP before upload. Maximum 2 MB.</small>{image&&<span>{image.name} · {(image.size/1024).toFixed(0)} KB</span>}</div>
 {created&&<p className="form-notice" role="status">Your product record is saved as a draft. Hygienic checks whether its first option already exists before retrying, so a slow response does not create a duplicate variant.</p>}
 <div className="form-review-note"><strong>Before publication</strong><p>Your listing goes through review. It is not visible in the public marketplace until approved by Hygienic.</p></div>
 {error&&<p className="form-error" role="alert">{error}</p>}<div className="partner-form-submit"><p>Product details, stock availability and photo requirements are checked before your listing is reviewed.</p><div className="form-button-group"><Button loading={busy} loadingLabel={created?(variantCreated?"Submitting product":"Saving first option"):"Creating product"} disabled={categories.length===0}>{created?(variantCreated?"Retry and submit product":"Save first option and submit"):"Create and submit for review"}</Button>{created&&<Button variant="outline" type="button" disabled={busy} loading={busy} loadingLabel="Submitting product" onClick={submitWithoutImage}>Submit without photo</Button>}</div></div>
 </form>;
}