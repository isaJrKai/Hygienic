import {NextResponse} from "next/server";
import {createClient} from "@/lib/supabase/server";

function getSafeNextPath(next:string|null,origin:string){
 if(!next||!next.startsWith("/")||next.startsWith("//"))return "/account";
 try{
  const destination=new URL(next,origin);
  if(destination.origin===new URL(origin).origin){
   return destination.pathname+destination.search+destination.hash;
  }
 }catch{/* Fall through to the account page. */}
 return "/account";
}

export async function GET(request:Request){
 const requestUrl=new URL(request.url);
 const next=getSafeNextPath(requestUrl.searchParams.get("next"),requestUrl.origin);
 const code=requestUrl.searchParams.get("code");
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
 signInUrl.searchParams.set("next",next);
 const response=NextResponse.redirect(signInUrl);
 response.headers.set("Cache-Control","no-store");
 return response;
}
