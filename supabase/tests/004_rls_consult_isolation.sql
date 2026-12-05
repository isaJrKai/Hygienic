BEGIN;

SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.specialist_id','50000000-0000-0000-0000-00000000000a',true);
SELECT set_config('app.role','specialist',true);

DO $$
BEGIN
  IF EXISTS (
    SELECT 1 FROM app.bookings
    WHERE specialist_id = '50000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'specialist A can read specialist B bookings';
  END IF;

  IF EXISTS (
    SELECT 1
    FROM app.consult_messages m
    JOIN app.bookings b ON b.id = m.booking_id
    WHERE b.specialist_id = '50000000-0000-0000-0000-00000000000b'
  ) THEN
    RAISE EXCEPTION 'specialist A can read specialist B messages';
  END IF;
END $$;

-- Ordinary administrators must not receive direct consultation-message access.
SELECT set_config('app.specialist_id','',true);
SELECT set_config('app.role','ops_admin',true);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM app.consult_messages) THEN
    RAISE EXCEPTION 'admin has direct consultation message access';
  END IF;
END $$;


-- A client cannot attach a completed booking review to a different specialist.
SELECT set_config('app.user_id','00000000-0000-0000-0000-00000000000f',true);
SELECT set_config('app.specialist_id','',true);
SELECT set_config('app.role','shopper',true);

DO $$
BEGIN
  BEGIN
    INSERT INTO app.consult_reviews
      (booking_id,specialist_id,client_user_id,rating,body,status)
    VALUES
      ('52000000-0000-0000-0000-00000000000b',
       '50000000-0000-0000-0000-00000000000a',
       '00000000-0000-0000-0000-00000000000f',
       5,'Synthetic cross-specialist test','published');
    RAISE EXCEPTION 'client attached a review to the wrong specialist';
  EXCEPTION WHEN insufficient_privilege THEN
    NULL;
  END;\nEND $$;

ROLLBACK;