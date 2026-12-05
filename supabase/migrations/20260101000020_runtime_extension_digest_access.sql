-- Grant only the extension access required by the application role.
-- The schema remains outside PostgREST's exposed schemas.
GRANT USAGE ON SCHEMA extensions TO hygienic_app;
GRANT EXECUTE ON FUNCTION extensions.digest(text, text) TO hygienic_app;
