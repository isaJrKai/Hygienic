class RetryableJobError(Exception):
    """A transient error; the outbox job should be retried."""


class PermanentJobError(Exception):
    """An invalid or unsupported job; send it to the dead-letter queue."""
