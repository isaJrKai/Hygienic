import {NextResponse} from "next/server";
import {createClient} from "@/lib/supabase/server";

function getSafeNextPath(value:string|null){
 if(!value||!value.startsWith("/")||value.startsWith("//"))return "/account";
 try{
  const target=new URL(value,"https://hygienic-web.vercel.app");
  if(target.origin==="https://hygienic-web.vercel.app"){
   return target.pathname+target.search+target.hash;
  }
 }catch{/* Ignore an invalid next path. */}
 return "/account";
}

export async function GET(request:Request){
 const requestUrl=new URL(request.url);
 const code=requestUrl.searchParams.get("code");
 const next=getSafeNextPath(requestUrl.searchParams.get("next"));
 if(code){
  const supabase=await createClient();
  const {error}=await supabase.auth.exchangeCodeForSession(code);
  if(!error){
   const response=NextResponse.redirect(new URL(next,requestUrl.origin));
   response.headers.set("Cache-Control","no-store");
   return response;
  }
 }
 const signInUrl=new URL("/sign-in",requestUrl.origin);
 signInUrl.searchParams.set("error","auth_callback");
 const response=NextResponse.redirect(signInUrl);
 response.headers.set("Cache-Control","no-store");
 return response;
}
