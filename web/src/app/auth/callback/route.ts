import {NextResponse} from "next/server";
import {createClient} from "@/lib/supabase/server";

export async function GET(request:Request){
 const requestUrl=new URL(request.url);
 const code=requestUrl.searchParams.get("code");
 if(code){
  const supabase=await createClient();
  const {error}=await supabase.auth.exchangeCodeForSession(code);
  if(!error){
   const response=NextResponse.redirect(new URL("/account",requestUrl.origin));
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
