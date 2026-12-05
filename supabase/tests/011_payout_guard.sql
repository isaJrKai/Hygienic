-- Payout creation belongs to hygienic_worker, not the request API role.
BEGIN;
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','system',true);
DO $part3$
BEGIN
  BEGIN
    INSERT INTO app.payouts
      (vendor_id,period_start,period_end,amount_ugx,destination_phone_e164,network,our_ref)
    VALUES
      ('40000000-0000-0000-0000-00000000000a','2027-01-01','2027-01-31',
       5000,'+256770000001','mtn','PART3-PAYOUT-BLOCK-001');
    RAISE EXCEPTION 'payout was created while destination change was pending';
  EXCEPTION WHEN SQLSTATE '55000' THEN
    NULL;
  END;
END $part3$;
ROLLBACK;
