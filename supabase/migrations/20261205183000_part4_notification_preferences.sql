-- Per-channel recipient opt-in and lease ownership for external notifications.
CREATE TABLE app.notification_preferences (
  user_id uuid PRIMARY KEY REFERENCES app.profiles(id) ON DELETE CASCADE,
  sms_enabled boolean NOT NULL DEFAULT false,
  whatsapp_enabled boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TRIGGER notification_preferences_touch
  BEFORE UPDATE ON app.notification_preferences
  FOR EACH ROW EXECUTE FUNCTION app.touch_updated_at();

ALTER TABLE app.notification_preferences ENABLE ROW LEVEL SECURITY;
ALTER TABLE app.notification_preferences FORCE ROW LEVEL SECURITY;

CREATE POLICY notification_preferences_owner_read
  ON app.notification_preferences FOR SELECT
  USING (user_id = app.current_user_id() OR app.is_system());

CREATE POLICY notification_preferences_owner_insert
  ON app.notification_preferences FOR INSERT
  WITH CHECK (user_id = app.current_user_id() OR app.is_system());

CREATE POLICY notification_preferences_owner_update
  ON app.notification_preferences FOR UPDATE
  USING (user_id = app.current_user_id() OR app.is_system())
  WITH CHECK (user_id = app.current_user_id() OR app.is_system());

GRANT SELECT, INSERT, UPDATE ON app.notification_preferences
  TO authenticated, hygienic_app;
GRANT SELECT ON app.notification_preferences TO hygienic_worker;

ALTER TABLE app.notifications ADD COLUMN claimed_by text;
