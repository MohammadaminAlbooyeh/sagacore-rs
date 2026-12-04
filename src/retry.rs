use std::future::Future;
use std::time::Duration;

/// Per-step retry policy for transient failures (e.g. a momentary network
/// blip calling a downstream service) that shouldn't trigger a full saga
/// rollback just because of a brief glitch.
#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_backoff: Duration,
    pub backoff_multiplier: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 1,
            initial_backoff: Duration::from_millis(100),
            backoff_multiplier: 2.0,
        }
    }
}

impl RetryPolicy {
    pub fn new(max_attempts: u32) -> Self {
        Self {
            max_attempts: max_attempts.max(1),
            ..Default::default()
        }
    }

    pub fn with_backoff(mut self, initial: Duration, multiplier: f64) -> Self {
        self.initial_backoff = initial;
        self.backoff_multiplier = multiplier;
        self
    }

    /// Run `op`, retrying on failure up to `max_attempts` times with
    /// exponential backoff between attempts. The last error is returned if
    /// every attempt fails.
    pub async fn run<F, Fut, T, E>(&self, mut op: F) -> Result<T, E>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let mut backoff = self.initial_backoff;
        let mut attempt = 0;

        loop {
            attempt += 1;
            match op().await {
                Ok(value) => return Ok(value),
                Err(_) if attempt < self.max_attempts => {
                    tokio::time::sleep(backoff).await;
                    backoff = backoff.mul_f64(self.backoff_multiplier);
                }
                Err(err) => return Err(err),
            }
        }
    }
}
