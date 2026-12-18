import {NextRequest,NextResponse} from "next/server";
import {createClient} from "@/lib/supabase/server";

export async function GET(request:NextRequest){
 const url=new URL(request.url);
 const code=url.searchParams.get("code");
 const requestedNext=url.searchParams.get("next");
 const next=requestedNext&&requestedNext.startsWith("/")&&!requestedNext.startsWith("//")
  ?requestedNext
  :"/account";

 if(code){
  try{
   const supabase=await createClient();
   const {error}=await supabase.auth.exchangeCodeForSession(code);
   if(!error){
    return NextResponse.redirect(new URL(next,url.origin));
   }
  }catch{
   // Keep provider details and authorization codes out of the redirect URL.
  }
 }

 const signInUrl=new URL("/sign-in",url.origin);
 signInUrl.searchParams.set("error","auth_callback");
 return NextResponse.redirect(signInUrl);
}
