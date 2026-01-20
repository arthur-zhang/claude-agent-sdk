//! Type definitions for Claude SDK.
//!
//! This module provides Rust type definitions that mirror the Python SDK types,
//! maintaining 100% logical consistency with the original Python implementation.

use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use async_trait::async_trait;

/// Permission modes
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "acceptEdits")]
    AcceptEdits,
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "bypassPermissions")]
    BypassPermissions,
}

/// SDK Beta features - see https://docs.anthropic.com/en/api/beta-headers
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SdkBeta {
    #[serde(rename = "context-1m-2025-08-07")]
    Context1m20250807,
}

/// Agent definition setting sources
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SettingSource {
    User,
    Project,
    Local,
}

// ============================================================================
// System Prompt and Tools Preset Types
// ============================================================================

/// System prompt preset configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemPromptPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: SystemPromptPresetType,
    pub append: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SystemPromptPresetType {
    ClaudeCode,
}

/// Tools preset configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: ToolsPresetType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolsPresetType {
    ClaudeCode,
}

/// Agent definition configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDefinition {
    pub description: String,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<AgentModel>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AgentModel {
    Sonnet,
    Opus,
    Haiku,
    Inherit,
}

// ============================================================================
// Permission Update Types
// ============================================================================

/// Permission update destination
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum PermissionUpdateDestination {
    UserSettings,
    ProjectSettings,
    LocalSettings,
    Session,
}

/// Permission behavior
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum PermissionBehavior {
    Allow,
    Deny,
    Ask,
}

/// Permission rule value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRuleValue {
    pub tool_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_content: Option<String>,
}

/// Permission update configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionUpdate {
    #[serde(rename = "type")]
    pub update_type: PermissionUpdateType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<PermissionRuleValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior: Option<PermissionBehavior>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<PermissionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directories: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<PermissionUpdateDestination>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PermissionUpdateType {
    AddRules,
    ReplaceRules,
    RemoveRules,
    SetMode,
    AddDirectories,
    RemoveDirectories,
}

/// Permission rule dict format for to_dict() compatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRuleDict {
    pub tool_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_content: Option<String>,
}

/// Converted dictionary format matching TypeScript control protocol
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionUpdateDict {
    #[serde(rename = "type")]
    pub update_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<PermissionRuleDict>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directories: Option<Vec<String>>,
}

impl PermissionUpdate {
    /// Convert PermissionUpdate to dictionary format matching TypeScript control protocol.
    pub fn to_dict(&self) -> PermissionUpdateDict {
        let mut result = PermissionUpdateDict {
            update_type: match self.update_type {
                PermissionUpdateType::AddRules => "addRules".to_string(),
                PermissionUpdateType::ReplaceRules => "replaceRules".to_string(),
                PermissionUpdateType::RemoveRules => "removeRules".to_string(),
                PermissionUpdateType::SetMode => "setMode".to_string(),
                PermissionUpdateType::AddDirectories => "addDirectories".to_string(),
                PermissionUpdateType::RemoveDirectories => "removeDirectories".to_string(),
            },
            destination: self.destination.as_ref().map(|d| match d {
                PermissionUpdateDestination::UserSettings => "userSettings".to_string(),
                PermissionUpdateDestination::ProjectSettings => "projectSettings".to_string(),
                PermissionUpdateDestination::LocalSettings => "localSettings".to_string(),
                PermissionUpdateDestination::Session => "session".to_string(),
            }),
            rules: None,
            behavior: None,
            mode: None,
            directories: None,
        };

        // Handle different type variants
        match &self.update_type {
            PermissionUpdateType::AddRules
            | PermissionUpdateType::ReplaceRules
            | PermissionUpdateType::RemoveRules => {
                // Rules-based variants require rules and behavior
                if let Some(rules) = &self.rules {
                    result.rules = Some(
                        rules
                            .iter()
                            .map(|rule| PermissionRuleDict {
                                tool_name: rule.tool_name.clone(),
                                rule_content: rule.rule_content.clone(),
                            })
                            .collect()
                    );
                }
                if let Some(behavior) = &self.behavior {
                    result.behavior = Some(match behavior {
                        PermissionBehavior::Allow => "allow".to_string(),
                        PermissionBehavior::Deny => "deny".to_string(),
                        PermissionBehavior::Ask => "ask".to_string(),
                    });
                }
            }
            PermissionUpdateType::SetMode => {
                // Mode variant requires mode
                if let Some(mode) = &self.mode {
                    result.mode = Some(match mode {
                        PermissionMode::Default => "default".to_string(),
                        PermissionMode::AcceptEdits => "acceptEdits".to_string(),
                        PermissionMode::Plan => "plan".to_string(),
                        PermissionMode::BypassPermissions => "bypassPermissions".to_string(),
                    });
                }
            }
            PermissionUpdateType::AddDirectories | PermissionUpdateType::RemoveDirectories => {
                // Directory variants require directories
                result.directories = self.directories.clone();
            }
        }

        result
    }
}

// ============================================================================
// Tool Callback Types
// ============================================================================

/// Context information for tool permission callbacks.
#[derive(Debug, Clone)]
pub struct ToolPermissionContext {
    /// Future: abort signal support
    pub signal: Option<()>,
    /// Permission suggestions from CLI
    pub suggestions: Vec<PermissionUpdate>,
}

impl Default for ToolPermissionContext {
    fn default() -> Self {
        Self {
            signal: None,
            suggestions: Vec::new(),
        }
    }
}

/// Allow permission result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResultAllow {
    #[serde(default = "default_allow_behavior")]
    pub behavior: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_input: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_permissions: Option<Vec<PermissionUpdate>>,
}

fn default_allow_behavior() -> String {
    "allow".to_string()
}

impl Default for PermissionResultAllow {
    fn default() -> Self {
        Self {
            behavior: "allow".to_string(),
            updated_input: None,
            updated_permissions: None,
        }
    }
}

/// Deny permission result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionResultDeny {
    #[serde(default = "default_deny_behavior")]
    pub behavior: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub interrupt: bool,
}

fn default_deny_behavior() -> String {
    "deny".to_string()
}

impl Default for PermissionResultDeny {
    fn default() -> Self {
        Self {
            behavior: "deny".to_string(),
            message: String::new(),
            interrupt: false,
        }
    }
}

/// Permission result union type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionResult {
    Allow(PermissionResultAllow),
    Deny(PermissionResultDeny),
}

impl From<PermissionResultAllow> for PermissionResult {
    fn from(value: PermissionResultAllow) -> Self {
        Self::Allow(value)
    }
}

impl From<PermissionResultDeny> for PermissionResult {
    fn from(value: PermissionResultDeny) -> Self {
        Self::Deny(value)
    }
}

// ============================================================================
// Hook Types
// ============================================================================

/// Supported hook event types.
/// Due to setup limitations, the Python SDK does not support SessionStart,
/// SessionEnd, and Notification hooks.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum HookEvent {
    PreToolUse,
    PostToolUse,
    UserPromptSubmit,
    Stop,
    SubagentStop,
    PreCompact,
}

// ============================================================================
// Hook Input Types
// ============================================================================

/// Base hook input fields present across many hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseHookInput {
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for PreToolUse hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolUseHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    pub tool_name: String,
    #[serde(rename = "toolInput")]
    pub tool_input: serde_json::Value,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for PostToolUse hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostToolUseHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    pub tool_name: String,
    #[serde(rename = "toolInput")]
    pub tool_input: serde_json::Value,
    #[serde(rename = "toolResponse")]
    pub tool_response: serde_json::Value,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for UserPromptSubmit hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPromptSubmitHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    pub prompt: String,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for Stop hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(rename = "stopHookActive")]
    pub stop_hook_active: bool,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for SubagentStop hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubagentStopHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(rename = "stopHookActive")]
    pub stop_hook_active: bool,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

/// Input data for PreCompact hook events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreCompactHookInput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    pub trigger: PreCompactTrigger,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_instructions: Option<String>,
    pub session_id: String,
    pub transcript_path: String,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PreCompactTrigger {
    Manual,
    Auto,
}

/// Union type for all hook inputs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookInput {
    PreToolUse(PreToolUseHookInput),
    PostToolUse(PostToolUseHookInput),
    UserPromptSubmit(UserPromptSubmitHookInput),
    Stop(StopHookInput),
    SubagentStop(SubagentStopHookInput),
    PreCompact(PreCompactHookInput),
}

// ============================================================================
// Hook Output Types
// ============================================================================

/// Hook-specific output for PreToolUse events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolUseHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "permissionDecisionReason")]
    pub permission_decision_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "updatedInput")]
    pub updated_input: Option<serde_json::Value>,
}

/// Hook-specific output for PostToolUse events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostToolUseHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "additionalContext")]
    pub additional_context: Option<String>,
}

/// Hook-specific output for UserPromptSubmit events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPromptSubmitHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "additionalContext")]
    pub additional_context: Option<String>,
}

/// Hook-specific output for SessionStart events (for completeness).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartHookSpecificOutput {
    #[serde(rename = "hookEventName")]
    pub hook_event_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "additionalContext")]
    pub additional_context: Option<String>,
}

/// Union type for hook-specific outputs.
/// Note: This uses serde_json::Value for hook_specific_output in SyncHookJSONOutput
/// because untagged enums with Deserialize cannot be used in optional fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookSpecificOutput {
    PreToolUse(PreToolUseHookSpecificOutput),
    PostToolUse(PostToolUseHookSpecificOutput),
    UserPromptSubmit(UserPromptSubmitHookSpecificOutput),
    SessionStart(SessionStartHookSpecificOutput),
}

// ============================================================================
// Hook JSON Output Types
// ============================================================================

/// Async hook output that defers hook execution.
///
/// See https://docs.anthropic.com/en/docs/claude-code/hooks#advanced%3A-json-output
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AsyncHookJSONOutput {
    /// Using async_ to avoid Python keyword (converted to "async" for CLI)
    #[serde(rename = "async")]
    pub async_: bool,
    /// Optional timeout in milliseconds for the async operation.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "asyncTimeout")]
    pub async_timeout: Option<i64>,
}

impl AsyncHookJSONOutput {
    pub fn new() -> Self {
        Self {
            async_: true,
            async_timeout: None,
        }
    }

    pub fn with_timeout(mut self, timeout: i64) -> Self {
        self.async_timeout = Some(timeout);
        self
    }
}

impl Default for AsyncHookJSONOutput {
    fn default() -> Self {
        Self::new()
    }
}

/// Synchronous hook output with control and decision fields.
///
/// Common Control Fields:
/// - `continue_`: Whether Claude should proceed after hook execution (default: true).
///   Note: This is converted to "continue" when sent to the CLI.
/// - `suppress_output`: Hide stdout from transcript mode (default: false).
/// - `stop_reason`: Message shown when continue is false.
///
/// Decision Fields:
/// - `decision`: Set to "block" to indicate blocking behavior.
/// - `system_message`: Warning message displayed to the user.
/// - `reason`: Feedback message for Claude about the decision.
///
/// Hook-Specific Output:
/// - `hook_specific_output`: Event-specific controls (stored as JSON value).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SyncHookJSONOutput {
    /// Using continue_ to avoid Python keyword (converted to "continue" for CLI)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "continue")]
    pub continue_: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress_output: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "stopReason")]
    pub stop_reason: Option<String>,
    /// Decision: "block" is meaningful for most hooks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "systemMessage")]
    pub system_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "hookSpecificOutput")]
    pub hook_specific_output: Option<serde_json::Value>,
}

/// Union type for hook JSON output.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HookJSONOutput {
    Async(AsyncHookJSONOutput),
    Sync(SyncHookJSONOutput),
}

impl From<AsyncHookJSONOutput> for HookJSONOutput {
    fn from(value: AsyncHookJSONOutput) -> Self {
        Self::Async(value)
    }
}

impl From<SyncHookJSONOutput> for HookJSONOutput {
    fn from(value: SyncHookJSONOutput) -> Self {
        Self::Sync(value)
    }
}

/// Context information for hook callbacks.
#[derive(Debug, Clone)]
pub struct HookContext {
    /// Reserved for future abort signal support. Currently always None.
    pub signal: Option<()>,
}

impl Default for HookContext {
    fn default() -> Self {
        Self { signal: None }
    }
}

// ============================================================================
// Hook Matcher Configuration
// ============================================================================

/// Hook matcher configuration.
///
/// See https://docs.anthropic.com/en/docs/claude-code/hooks#structure for the
/// expected string value. For example, for PreToolUse, the matcher can be
/// a tool name like "Bash" or a combination of tool names like "Write|MultiEdit|Edit".
///
/// Note: This struct does not implement Serialize/Deserialize because it contains
/// HookCallback which is a trait object. In the Python SDK, hooks are stored as
/// callable functions which also cannot be directly serialized.
#[derive(Clone)]
pub struct HookMatcher {
    /// Matcher string (e.g., tool name or combination)
    pub matcher: Option<String>,
    /// A list of hook callback functions (trait objects)
    pub hooks: Vec<HookCallback>,
    /// Timeout in seconds for all hooks in this matcher (default: 60)
    pub timeout: Option<f64>,
}

impl std::fmt::Debug for HookMatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HookMatcher")
            .field("matcher", &self.matcher)
            .field("hooks", &"<hooks>")
            .field("timeout", &self.timeout)
            .finish()
    }
}

impl Default for HookMatcher {
    fn default() -> Self {
        Self {
            matcher: None,
            hooks: Vec::new(),
            timeout: None,
        }
    }
}

// ============================================================================
// MCP Server Configuration Types
// ============================================================================

/// MCP stdio server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStdioServerConfig {
    /// Optional for backwards compatibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_type: Option<String>,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, String>>,
}

/// MCP SSE server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpSSEServerConfig {
    #[serde(rename = "type")]
    pub config_type: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

/// MCP HTTP server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpHttpServerConfig {
    #[serde(rename = "type")]
    pub config_type: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

/// SDK MCP server configuration (placeholder).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpSdkServerConfig {
    #[serde(rename = "type")]
    pub config_type: String,
    pub name: String,
    /// Instance placeholder - would be a trait object in real implementation
    pub instance: Option<serde_json::Value>,
}

/// Union type for MCP server configurations.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpServerConfig {
    Stdio(McpStdioServerConfig),
    SSE(McpSSEServerConfig),
    Http(McpHttpServerConfig),
    Sdk(McpSdkServerConfig),
}

// ============================================================================
// SDK Plugin Configuration
// ============================================================================

/// SDK plugin configuration.
///
/// Currently only local plugins are supported via the 'local' type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SdkPluginConfig {
    #[serde(rename = "type")]
    pub config_type: String,
    pub path: String,
}

// ============================================================================
// Sandbox Configuration Types
// ============================================================================

/// Network configuration for sandbox.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SandboxNetworkConfig {
    /// Unix socket paths accessible in sandbox (e.g., SSH agents).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_unix_sockets: Option<Vec<String>>,
    /// Allow all Unix sockets (less secure).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_all_unix_sockets: Option<bool>,
    /// Allow binding to localhost ports (macOS only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_local_binding: Option<bool>,
    /// HTTP proxy port if bringing your own proxy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_proxy_port: Option<i32>,
    /// SOCKS5 proxy port if bringing your own proxy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socks_proxy_port: Option<i32>,
}

/// Violations to ignore in sandbox.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SandboxIgnoreViolations {
    /// File paths for which violations should be ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<Vec<String>>,
    /// Network hosts for which violations should be ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<Vec<String>>,
}

/// Sandbox settings configuration.
///
/// This controls how Claude Code sandboxes bash commands for filesystem
/// and network isolation.
///
/// **Important:** Filesystem and network restrictions are configured via permission
/// rules, not via these sandbox settings:
/// - Filesystem read restrictions: Use Read deny rules
/// - Filesystem write restrictions: Use Edit allow/deny rules
/// - Network restrictions: Use WebFetch allow/deny rules
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SandboxSettings {
    /// Enable bash sandboxing (macOS/Linux only). Default: false
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Auto-approve bash commands when sandboxed. Default: true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_allow_bash_if_sandboxed: Option<bool>,
    /// Commands that should run outside the sandbox (e.g., ["git", "docker"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_commands: Option<Vec<String>>,
    /// Allow commands to bypass sandbox via dangerouslyDisableSandbox.
    /// When false, all commands must run sandboxed (or be in excludedCommands). Default: true
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_unsandboxed_commands: Option<bool>,
    /// Network configuration for sandbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<SandboxNetworkConfig>,
    /// Violations to ignore.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_violations: Option<SandboxIgnoreViolations>,
    /// Enable weaker sandbox for unprivileged Docker environments (Linux only).
    /// Reduces security. Default: false
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "enableWeakerNestedSandbox")]
    pub enable_weaker_nested_sandbox: Option<bool>,
}

// ============================================================================
// Content Block Types
// ============================================================================

/// Text content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextBlock {
    pub text: String,
}

/// Thinking content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThinkingBlock {
    pub thinking: String,
    pub signature: String,
}

/// Tool use content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolUseBlock {
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

/// Tool result content block.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResultBlock {
    #[serde(rename = "toolUseId")]
    pub tool_use_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<ToolResultContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "isError")]
    pub is_error: Option<bool>,
}

/// Tool result content can be a string or a list of dicts.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolResultContent {
    String(String),
    List(Vec<serde_json::Value>),
}

// Union type for all content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ContentBlock {
    Text(TextBlock),
    Thinking(ThinkingBlock),
    ToolUse(ToolUseBlock),
    ToolResult(ToolResultBlock),
}

// ============================================================================
// Message Types
// ============================================================================

/// Assistant message error types.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AssistantMessageError {
    AuthenticationFailed,
    BillingError,
    RateLimit,
    InvalidRequest,
    ServerError,
    Unknown,
}

/// User message.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserMessage {
    pub content: UserMessageContent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "parentToolUseId")]
    pub parent_tool_use_id: Option<String>,
}

/// User message content can be a string or a list of content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserMessageContent {
    String(String),
    Blocks(Vec<ContentBlock>),
}

/// Assistant message with content blocks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantMessage {
    pub content: Vec<ContentBlock>,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "parentToolUseId")]
    pub parent_tool_use_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<AssistantMessageError>,
}

/// System message with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMessage {
    pub subtype: String,
    pub data: serde_json::Value,
}

/// Result message with cost and usage information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultMessage {
    pub subtype: String,
    #[serde(rename = "durationMs")]
    pub duration_ms: i64,
    #[serde(rename = "durationApiMs")]
    pub duration_api_ms: i64,
    #[serde(rename = "isError")]
    pub is_error: bool,
    #[serde(rename = "numTurns")]
    pub num_turns: i64,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "totalCostUsd")]
    pub total_cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_output: Option<serde_json::Value>,
}

/// Stream event for partial message updates during streaming.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamEvent {
    pub uuid: String,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    /// The raw Anthropic API stream event
    pub event: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "parentToolUseId")]
    pub parent_tool_use_id: Option<String>,
}

/// Union type for all message types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Message {
    User(UserMessage),
    Assistant(AssistantMessage),
    System(SystemMessage),
    Result(ResultMessage),
    Stream(StreamEvent),
}

// ============================================================================
// Tools Preset Type for Options
// ============================================================================

/// Tools preset type for ClaudeAgentOptions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionsToolsPreset {
    #[serde(rename = "type")]
    pub preset_type: String,
    pub preset: ToolsPresetType,
}

// ============================================================================
// Claude Agent Options
// ============================================================================

/// Query options for Claude SDK.
///
/// Note: The `hooks` field is stored as JSON value because HookMatcher contains
/// trait objects (HookCallback) which cannot be serialized. This matches the
/// Python SDK where hooks are callable functions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeAgentOptions {
    // Tools configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<ToolsOption>,
    #[serde(skip_serializing_if = "Vec::is_empty", default = "Vec::new")]
    pub allowed_tools: Vec<String>,

    // System prompt configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "systemPrompt")]
    pub system_prompt: Option<SystemPromptOption>,

    // MCP servers
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "mcpServers")]
    pub mcp_servers: Option<McpServersOption>,

    // Permission and conversation settings
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "permissionMode")]
    pub permission_mode: Option<PermissionMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "continueConversation")]
    pub continue_conversation: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "maxTurns")]
    pub max_turns: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "maxBudgetUsd")]
    pub max_budget_usd: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty", default = "Vec::new")]
    #[serde(rename = "disallowedTools")]
    pub disallowed_tools: Vec<String>,

    // Model settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "fallbackModel")]
    pub fallback_model: Option<String>,

    // Beta features - see https://docs.anthropic.com/en/api/beta-headers
    #[serde(skip_serializing_if = "Vec::is_empty", default = "Vec::new")]
    pub betas: Vec<SdkBeta>,

    // Permission prompt settings
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "permissionPromptToolName")]
    pub permission_prompt_tool_name: Option<String>,

    // Working directory and CLI settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "cliPath")]
    pub cli_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default = "Vec::new")]
    #[serde(rename = "addDirs")]
    pub add_dirs: Vec<String>,

    // Environment variables
    #[serde(skip_serializing_if = "HashMap::is_empty", default = "HashMap::new")]
    pub env: HashMap<String, String>,

    // Extra CLI flags
    #[serde(skip_serializing_if = "HashMap::is_empty", default = "HashMap::new")]
    #[serde(rename = "extraArgs")]
    pub extra_args: HashMap<String, Option<String>>,

    // Buffer settings
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "maxBufferSize")]
    pub max_buffer_size: Option<i64>,

    // Tool permission callback
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "canUseTool")]
    pub can_use_tool: Option<String>, // Function name or reference in practice

    // Hook configurations - serialized as JSON value since HookMatcher contains callbacks
    /// Note: This is stored as JSON because HookMatcher contains trait objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hooks: Option<serde_json::Value>,

    // User setting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,

    // Partial message streaming support
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "includePartialMessages")]
    pub include_partial_messages: Option<bool>,

    // Session forking
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "forkSession")]
    pub fork_session: Option<bool>,

    // Agent definitions for custom agents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents: Option<HashMap<String, AgentDefinition>>,

    // Setting sources to load (user, project, local)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "settingSources")]
    pub setting_sources: Option<Vec<SettingSource>>,

    // Sandbox configuration for bash command isolation.
    /// Filesystem and network restrictions are derived from permission rules (Read/Edit/WebFetch),
    /// not from these sandbox settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<SandboxSettings>,

    // Plugin configurations for custom plugins
    #[serde(skip_serializing_if = "Vec::is_empty", default = "Vec::new")]
    pub plugins: Vec<SdkPluginConfig>,

    // Max tokens for thinking blocks
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "maxThinkingTokens")]
    pub max_thinking_tokens: Option<i64>,

    // Output format for structured outputs (matches Messages API structure)
    /// Example: {"type": "json_schema", "schema": {"type": "object", "properties": {...}}}
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "outputFormat")]
    pub output_format: Option<serde_json::Value>,

    // Enable file checkpointing to track file changes during the session.
    /// When enabled, files can be rewound to their state at any user message
    /// using `ClaudeSDKClient.rewind_files()`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "enableFileCheckpointing")]
    pub enable_file_checkpointing: Option<bool>,
}

/// Full Claude options with hooks for runtime use.
///
/// This is a non-serializable version that includes the actual hook callbacks.
/// Use `ClaudeAgentOptions` for serialization/deserialization.
#[derive(Debug, Clone, Default)]
pub struct ClaudeAgentOptionsWithHooks {
    /// The serializable options
    pub options: ClaudeAgentOptions,
    /// Hook configurations (not serializable due to trait objects)
    pub hooks: Option<HashMap<HookEvent, Vec<HookMatcher>>>,
}

/// Tools option can be a list of strings or a preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolsOption {
    Strings(Vec<String>),
    Preset(OptionsToolsPreset),
}

/// System prompt option can be a string or a preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SystemPromptOption {
    String(String),
    Preset(SystemPromptPreset),
}

/// MCP servers option can be a dict or a string/path.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum McpServersOption {
    Dict(HashMap<String, serde_json::Value>),
    String(String),
}

// ============================================================================
// SDK Control Protocol Types
// ============================================================================

/// SDK Control Protocol Request Types
///
/// These represent the different control request subtypes that can be sent
/// between the SDK and the CLI.

/// Interrupt request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlInterruptRequest {
    pub subtype: String,
}

/// Permission request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlPermissionRequest {
    pub subtype: String,
    #[serde(rename = "toolName")]
    pub tool_name: String,
    pub input: serde_json::Value,
    // TODO: Add PermissionUpdate type here
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "permissionSuggestions")]
    pub permission_suggestions: Option<Vec<serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "blockedPath")]
    pub blocked_path: Option<String>,
}

/// Initialize request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlInitializeRequest {
    pub subtype: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hooks: Option<HashMap<String, serde_json::Value>>,
}

/// Set permission mode request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlSetPermissionModeRequest {
    pub subtype: String,
    /// TODO: Add PermissionMode
    pub mode: String,
}

/// Hook callback request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKHookCallbackRequest {
    pub subtype: String,
    #[serde(rename = "callbackId")]
    pub callback_id: String,
    pub input: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "toolUseId")]
    pub tool_use_id: Option<String>,
}

/// MCP message request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlMcpMessageRequest {
    pub subtype: String,
    #[serde(rename = "serverName")]
    pub server_name: String,
    pub message: serde_json::Value,
}

/// Rewind files request subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlRewindFilesRequest {
    pub subtype: String,
    #[serde(rename = "userMessageId")]
    pub user_message_id: String,
}

/// Inner request type for SDK control requests.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SDKControlRequestInner {
    Interrupt(SDKControlInterruptRequest),
    Permission(SDKControlPermissionRequest),
    Initialize(SDKControlInitializeRequest),
    SetPermissionMode(SDKControlSetPermissionModeRequest),
    HookCallback(SDKHookCallbackRequest),
    McpMessage(SDKControlMcpMessageRequest),
    RewindFiles(SDKControlRewindFilesRequest),
}

/// SDK Control Request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlRequest {
    #[serde(rename = "type")]
    pub request_type: String,
    #[serde(rename = "requestId")]
    pub request_id: String,
    pub request: SDKControlRequestInner,
}

/// Control response success subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlResponse {
    pub subtype: String,
    #[serde(rename = "requestId")]
    pub request_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<serde_json::Value>,
}

/// Control response error subtype.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControlErrorResponse {
    pub subtype: String,
    #[serde(rename = "requestId")]
    pub request_id: String,
    pub error: String,
}

/// Inner response type for SDK control responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SDKControlResponseInner {
    Success(ControlResponse),
    Error(ControlErrorResponse),
}

/// SDK Control Response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SDKControlResponse {
    #[serde(rename = "type")]
    pub response_type: String,
    pub response: SDKControlResponseInner,
}

// ============================================================================
// Traits and Callback Type Definitions
// ============================================================================

/// Trait for tool permission callbacks.
#[async_trait]
pub trait CanUseTool: Send + Sync {
    async fn call(
        &self,
        tool_name: String,
        input: serde_json::Value,
        context: ToolPermissionContext,
    ) -> PermissionResult;
}

/// Trait for hook callbacks.
#[async_trait]
pub trait HookCallbackFn: Send + Sync {
    async fn call(
        &self,
        input: HookInput,
        tool_use_id: Option<String>,
        context: HookContext,
    ) -> HookJSONOutput;
}

/// Wrapper type for hook callbacks.
pub type HookCallback = Arc<dyn HookCallbackFn>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_update_to_dict() {
        let update = PermissionUpdate {
            update_type: PermissionUpdateType::AddRules,
            rules: Some(vec![PermissionRuleValue {
                tool_name: "Bash".to_string(),
                rule_content: Some("allow".to_string()),
            }]),
            behavior: Some(PermissionBehavior::Allow),
            mode: None,
            directories: None,
            destination: Some(PermissionUpdateDestination::Session),
        };

        let dict = update.to_dict();
        assert_eq!(dict.update_type, "addRules");
        assert_eq!(dict.destination, Some("session".to_string()));
        assert!(dict.rules.is_some());
        assert_eq!(dict.behavior, Some("allow".to_string()));
    }

    #[test]
    fn test_content_block_serialization() {
        let text_block = TextBlock {
            text: "Hello, world!".to_string(),
        };
        let json = serde_json::to_string(&text_block).unwrap();
        assert!(json.contains("Hello, world!"));
    }
}
