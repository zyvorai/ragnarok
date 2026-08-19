-- Per-agent secret, issued at register and required on subsequent heartbeat/report
-- calls (X-Agent-Secret header), closing the previously-unauthenticated plain-HTTP
-- heartbeat/report surface. NULL for agents registered before this migration --
-- those are rejected until they re-register and pick up a secret.
ALTER TABLE guestkit_agents ADD COLUMN agent_secret TEXT;
