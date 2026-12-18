// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

//! `tools`: on-demand tools in the tool cache. This answers for a tool that is already there;
//! downloading and verifying one arrives with the asset service (L2-13) and `http` (L2-4d), so
//! a missing tool is `-32004` (not available) until then.

use serde_json::{Value, json};

use super::{Api, Endpoint, Origin, fail, invalid, text};
use crate::paths::check_id;
use crate::standin::CallError;

impl Api {
    pub(super) fn tools(&self, origin: &Origin<'_>, params: &Value) -> Result<Value, CallError> {
        let tool = text(params, "toolId")?;
        let version = text(params, "version")?;
        let bad = || {
            invalid(
                "croft-api-tools-ensure-badId",
                "A tool id and version are single names.",
            )
        };
        check_id(tool).map_err(|_| bad())?;
        check_id(version).map_err(|_| bad())?;
        // The path is for whoever runs the tool, which is a sidecar (ADR-58).
        if origin.endpoint != Endpoint::Sidecar {
            return Err(fail(
                -32004,
                "croft-api-tools-ensure-view",
                "Only a sprout's sidecar gets a tool's path.",
            ));
        }
        let folder = self.paths.tool_cache().join(tool).join(version);
        if !folder.is_dir() {
            return Err(fail(
                -32004,
                "croft-api-tools-ensure-unavailable",
                format!("{tool} {version} isn't in the tool cache."),
            ));
        }
        let path = folder.to_str().ok_or_else(|| {
            fail(
                -32603,
                "croft-api-tools-ensure-io",
                "Croft couldn't read the tool cache.",
            )
        })?;
        Ok(json!({ "path": path }))
    }
}
