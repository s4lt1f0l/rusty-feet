//! Pure-Rust client tick scheduler replacing `TickTasks.kt`.

#[derive(Debug, Clone)]
struct ScheduledTask {
    id: &'static str,
    next_tick: u64,
    interval: Option<u64>,
}

#[derive(Debug, Default)]
pub struct TickScheduler {
    pub client_ticks: u64,
    tasks: Vec<ScheduledTask>,
}

#[allow(dead_code)]
impl TickScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Schedule a one-shot task `delay_ticks` from now (replacing any task with the same `id`).
    pub fn schedule_once(&mut self, id: &'static str, delay_ticks: u64) {
        self.cancel(id);
        let next_tick = self.client_ticks.saturating_add(delay_ticks.max(1));
        self.tasks.push(ScheduledTask {
            id,
            next_tick,
            interval: None,
        });
    }

    /// Schedule a repeating task firing every `interval_ticks` (replacing any task with the same `id`).
    pub fn schedule_repeating(&mut self, id: &'static str, interval_ticks: u64) {
        self.cancel(id);
        let interval = interval_ticks.max(1);
        let next_tick = self.client_ticks.saturating_add(interval);
        self.tasks.push(ScheduledTask {
            id,
            next_tick,
            interval: Some(interval),
        });
    }

    pub fn cancel(&mut self, id: &'static str) {
        self.tasks.retain(|t| t.id != id);
    }

    pub fn clear(&mut self) {
        self.tasks.clear();
    }

    /// Advance the client tick counter by 1 and push all due task IDs into `due`.
    /// Allocates nothing when no task is due (or when `due` already has capacity).
    pub fn advance_client_tick(&mut self, due: &mut Vec<&'static str>) {
        self.client_ticks = self.client_ticks.saturating_add(1);
        let now = self.client_ticks;
        due.clear();
        if self.tasks.is_empty() {
            return;
        }
        let mut idx = 0;
        while idx < self.tasks.len() {
            if self.tasks[idx].next_tick <= now {
                let id = self.tasks[idx].id;
                due.push(id);
                if let Some(interval) = self.tasks[idx].interval {
                    self.tasks[idx].next_tick = now.saturating_add(interval);
                    idx += 1;
                } else {
                    self.tasks.swap_remove(idx);
                }
            } else {
                idx += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_one_shot_repeating_replace_and_cancel() {
        let mut sched = TickScheduler::new();
        let mut due = Vec::new();

        sched.advance_client_tick(&mut due);
        assert!(due.is_empty());
        assert_eq!(sched.client_ticks, 1);

        sched.schedule_once("once", 2);
        sched.schedule_repeating("rep", 2);
        sched.schedule_once("drop_me", 1);
        sched.cancel("drop_me");

        // Replace existing "once" with delay 3.
        sched.schedule_once("once", 3);

        sched.advance_client_tick(&mut due); // tick 2
        assert!(due.is_empty());

        sched.advance_client_tick(&mut due); // tick 3
        assert_eq!(due, vec!["rep"]);

        sched.advance_client_tick(&mut due); // tick 4
        assert_eq!(due, vec!["once"]);

        sched.advance_client_tick(&mut due); // tick 5
        assert_eq!(due, vec!["rep"]);

        sched.clear();
        sched.advance_client_tick(&mut due); // tick 6
        assert!(due.is_empty());
    }
}
