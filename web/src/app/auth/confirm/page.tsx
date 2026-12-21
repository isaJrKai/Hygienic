import type {Metadata} from "next";
import {Suspense} from "react";
import {ConfirmEmailLink} from "@/components/confirm-email-link";

export const dynamic="force-dynamic";
export const metadata:Metadata={title:"Complete sign-in"};

export default function ConfirmEmailPage(){
  return <div className="auth-page">
    <section className="auth-form-side" aria-label="Complete Hygienic sign-in">
      <Suspense fallback={<div className="auth-card">Preparing your secure sign-in…</div>}>
        <ConfirmEmailLink/>
      </Suspense>
    </section>
  </div>;
}
