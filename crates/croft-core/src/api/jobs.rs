// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `jobs`: background work a sprout shows to the user. A token belongs to the sprout that
//! started it; the user's Cancel reaches the sprout as `jobs.cancel` when it said the job can be.

use serde_json::{Value, json};

use super::{Api, Notice, Origin, fail, invalid, missing, text};
use crate::standin::CallError;

/// Jobs one sprout may have at once.
const PER_SPROUT: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub token: String,
    pub field: String,
    pub sprout: String,
    pub title: String,
    pub cancellable: bool,
    pub fraction: Option<f64>,
    pub message: Option<String>,
}

impl Api {
    pub(super) fn jobs(
        &self,
        origin: &Origin<'_>,
        method: &str,
        params: &Value,
    ) -> Result<Value, CallError> {
        let result = if method == "jobs.start" {
            let title = params
                .get("title")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid("croft-api-call-invalid", "`title` is missing."))?;
            let mut state = self.lock();
            let mine = state
                .jobs
                .values()
                .filter(|j| j.field == origin.field && j.sprout == origin.sprout)
                .count();
            if mine >= PER_SPROUT {
                return Err(invalid(
                    "croft-api-jobs-start-tooMany",
                    "This sprout has too many jobs running.",
                ));
            }
            state.next_job += 1;
            let token = format!("job-{}", state.next_job);
            state.jobs.insert(
                token.clone(),
                Job {
                    token: token.clone(),
                    field: origin.field.to_owned(),
                    sprout: origin.sprout.to_owned(),
                    title: title.to_owned(),
                    cancellable: params.get("cancellable").and_then(Value::as_bool) == Some(true),
                    fraction: None,
                    message: None,
                },
            );
            json!({ "token": token })
        } else {
            let token = text(params, "token")?;
            let mut state = self.lock();
            // Another sprout's token is as good as none.
            let job = state
                .jobs
                .get_mut(token)
                .filter(|j| j.field == origin.field && j.sprout == origin.sprout);
            if method == "jobs.update" {
                let job = job.ok_or_else(|| missing("croft-api-jobs-notFound", "No such job."))?;
                if let Some(fraction) = params.get("fraction").and_then(Value::as_f64) {
                    if !(0.0..=1.0).contains(&fraction) {
                        return Err(invalid(
                            "croft-api-jobs-update-fraction",
                            "`fraction` is between 0 and 1.",
                        ));
                    }
                    job.fraction = Some(fraction);
                }
                if let Some(message) = params.get("message").and_then(Value::as_str) {
                    job.message = Some(message.to_owned());
                }
            } else {
                if job.is_none() {
                    return Err(missing("croft-api-jobs-notFound", "No such job."));
                }
                state.jobs.remove(token);
            }
            Value::Null
        };
        self.notify(Notice::JobsChanged);
        Ok(result)
    }

    /// The jobs running now, for the status area.
    #[must_use]
    pub fn jobs_running(&self) -> Vec<Job> {
        self.lock().jobs.values().cloned().collect()
    }

    /// The user cancelled a job: tell its sprout, which finishes it.
    ///
    /// # Errors
    ///
    /// `-32002` for a job that isn't running, `-32003` for one its sprout said can't be cancelled.
    pub fn cancel_job(&self, token: &str) -> Result<(), CallError> {
        let job = self
            .lock()
            .jobs
            .get(token)
            .cloned()
            .ok_or_else(|| missing("croft-api-jobs-notFound", "No such job."))?;
        if !job.cancellable {
            return Err(fail(
                -32003,
                "croft-api-jobs-cancel-fixed",
                "This job can't be cancelled.",
            ));
        }
        self.notify(Notice::Deliver {
            field: job.field,
            sprout: job.sprout,
            method: "jobs.cancel",
            params: json!({ "token": token }),
            from: None,
        });
        Ok(())
    }
}
