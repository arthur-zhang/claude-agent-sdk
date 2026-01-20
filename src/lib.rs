//! Claude Agent SDK for Rust
//!
//! This library provides Rust bindings for the Claude Agent SDK,
//! maintaining 100% logical consistency with the Python implementation.

pub mod types;

// Re-export commonly used types for convenience
pub use types::{
    // Permission types
    PermissionMode,
    PermissionBehavior,
    PermissionUpdate,
    PermissionUpdateDestination,
    PermissionUpdateType,
    PermissionResult,
    PermissionResultAllow,
    PermissionResultDeny,
    ToolPermissionContext,
    PermissionRuleValue,

    // Hook types
    HookEvent,
    HookInput,
    HookJSONOutput,
    HookContext,
    HookMatcher,
    HookCallback,
    HookCallbackFn,
    AsyncHookJSONOutput,
    SyncHookJSONOutput,
    PreToolUseHookInput,
    PostToolUseHookInput,
    UserPromptSubmitHookInput,
    StopHookInput,
    SubagentStopHookInput,
    PreCompactHookInput,
    PreCompactTrigger,
    BaseHookInput,

    // Content and message types
    ContentBlock,
    TextBlock,
    ThinkingBlock,
    ToolUseBlock,
    ToolResultBlock,
    ToolResultContent,
    Message,
    UserMessage,
    UserMessageContent,
    AssistantMessage,
    SystemMessage,
    ResultMessage,
    StreamEvent,
    AssistantMessageError,

    // Configuration types
    ClaudeAgentOptions,
    ClaudeAgentOptionsWithHooks,
    AgentDefinition,
    SystemPromptPreset,
    SystemPromptPresetType,
    ToolsPreset,
    ToolsPresetType,
    AgentModel,
    ToolsOption,
    SystemPromptOption,
    McpServersOption,

    // MCP types
    McpServerConfig,
    McpStdioServerConfig,
    McpSSEServerConfig,
    McpHttpServerConfig,
    McpSdkServerConfig,

    // Sandbox types
    SandboxSettings,
    SandboxNetworkConfig,
    SandboxIgnoreViolations,

    // SDK Control Protocol
    SDKControlRequest,
    SDKControlResponse,
    SDKControlInterruptRequest,
    SDKControlPermissionRequest,
    SDKControlInitializeRequest,
    SDKControlSetPermissionModeRequest,
    SDKHookCallbackRequest,
    SDKControlMcpMessageRequest,
    SDKControlRewindFilesRequest,
    SDKControlRequestInner,
    ControlResponse,
    ControlErrorResponse,
    SDKControlResponseInner,

    // Other types
    SdkBeta,
    SettingSource,
    SdkPluginConfig,
    CanUseTool,

    // Hook output types
    HookSpecificOutput,
    PreToolUseHookSpecificOutput,
    PostToolUseHookSpecificOutput,
    UserPromptSubmitHookSpecificOutput,
    SessionStartHookSpecificOutput,
};
