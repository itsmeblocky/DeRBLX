use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{ChatVersion, InstanceId, PropertyValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_MSG_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextChatMessage {
    pub message_id: String,
    pub text: String,
    pub prefix_text: String,
    pub metadata: String,
    pub sender_user_id: Option<i64>,
    pub channel_name: String,
}

#[derive(Debug, Clone)]
pub struct TextChannel {
    pub name: String,
    pub user_ids: Vec<i64>,
    pub history: Vec<TextChatMessage>,
    pub message_received: RBXScriptSignal<TextChatMessage>,
}

impl TextChannel {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            user_ids: Vec::new(),
            history: Vec::new(),
            message_received: RBXScriptSignal::new("MessageReceived"),
        }
    }

    pub fn add_user_async(&mut self, user_id: i64) {
        if !self.user_ids.contains(&user_id) {
            self.user_ids.push(user_id);
        }
    }

    pub fn send_async(
        &mut self,
        sender_user_id: Option<i64>,
        text: impl Into<String>,
        metadata: impl Into<String>,
    ) -> TextChatMessage {
        let id = NEXT_MSG_ID.fetch_add(1, Ordering::SeqCst);
        let msg = TextChatMessage {
            message_id: format!("msg-{}", id),
            text: text.into(),
            prefix_text: sender_user_id
                .map(|u| format!("[User {}]:", u))
                .unwrap_or_else(|| "[System]:".to_string()),
            metadata: metadata.into(),
            sender_user_id,
            channel_name: self.name.clone(),
        };
        self.history.push(msg.clone());
        self.message_received.fire(msg.clone());
        msg
    }

    pub fn display_system_message(
        &mut self,
        system_message: impl Into<String>,
        metadata: impl Into<String>,
    ) -> TextChatMessage {
        self.send_async(None, system_message, metadata)
    }
}

#[derive(Debug, Clone)]
pub struct TextChatCommand {
    pub name: String,
    pub primary_alias: String,
    pub secondary_alias: String,
    pub enabled: bool,
    pub triggered: RBXScriptSignal<(i64, String)>,
}

impl TextChatCommand {
    pub fn new(
        name: impl Into<String>,
        primary_alias: impl Into<String>,
        secondary_alias: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            primary_alias: primary_alias.into(),
            secondary_alias: secondary_alias.into(),
            enabled: true,
            triggered: RBXScriptSignal::new("Triggered"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TextChatService {
    pub instance_id: InstanceId,
    pub chat_version: ChatVersion,
    pub create_default_text_channels: bool,
    pub create_default_commands: bool,
    pub channels: HashMap<String, TextChannel>,
    pub commands: HashMap<String, TextChatCommand>,
    pub message_received: RBXScriptSignal<TextChatMessage>,
    pub sending_message: RBXScriptSignal<TextChatMessage>,
}

impl TextChatService {
    pub fn new(instance_id: InstanceId) -> Self {
        let mut channels = HashMap::new();
        channels.insert("RBXGeneral".to_string(), TextChannel::new("RBXGeneral"));
        channels.insert("RBXSystem".to_string(), TextChannel::new("RBXSystem"));

        let mut commands = HashMap::new();
        commands.insert(
            "RBXHelpCommand".to_string(),
            TextChatCommand::new("RBXHelpCommand", "/help", "/?"),
        );
        commands.insert(
            "RBXWhisperCommand".to_string(),
            TextChatCommand::new("RBXWhisperCommand", "/whisper", "/w"),
        );

        Self {
            instance_id,
            chat_version: ChatVersion::TextChatService,
            create_default_text_channels: true,
            create_default_commands: true,
            channels,
            commands,
            message_received: RBXScriptSignal::new("MessageReceived"),
            sending_message: RBXScriptSignal::new("SendingMessage"),
        }
    }

    pub fn send_message(
        &mut self,
        channel_name: &str,
        sender_user_id: i64,
        text: &str,
    ) -> Option<TextChatMessage> {
        for cmd in self.commands.values() {
            if cmd.enabled
                && ((!cmd.primary_alias.is_empty() && text.starts_with(&cmd.primary_alias))
                    || (!cmd.secondary_alias.is_empty() && text.starts_with(&cmd.secondary_alias)))
            {
                cmd.triggered.fire((sender_user_id, text.to_string()));
            }
        }
        let ch = self.channels.get_mut(channel_name)?;
        let msg = ch.send_async(Some(sender_user_id), text, "");
        self.sending_message.fire(msg.clone());
        self.message_received.fire(msg.clone());
        Some(msg)
    }

    pub fn display_system_message(
        &mut self,
        system_message: &str,
        metadata: &str,
    ) -> TextChatMessage {
        let ch = self
            .channels
            .entry("RBXSystem".to_string())
            .or_insert_with(|| TextChannel::new("RBXSystem"));
        let msg = ch.display_system_message(system_message, metadata);
        self.message_received.fire(msg.clone());
        msg
    }
}

impl RobloxService for TextChatService {
    fn service_name(&self) -> &'static str {
        "TextChatService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "CreateDefaultTextChannels" => {
                Some(PropertyValue::Bool(self.create_default_text_channels))
            }
            "CreateDefaultCommands" => Some(PropertyValue::Bool(self.create_default_commands)),
            "ChatVersion" => Some(PropertyValue::String(format!("{:?}", self.chat_version))),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "CreateDefaultTextChannels" => {
                if let Some(b) = value.as_bool() {
                    self.create_default_text_channels = b;
                    return true;
                }
            }
            "CreateDefaultCommands" => {
                if let Some(b) = value.as_bool() {
                    self.create_default_commands = b;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct Chat {
    pub instance_id: InstanceId,
    pub bubble_chat_enabled: bool,
    pub load_default_chat: bool,
    blocked_words: Vec<String>,
    pub chatted: RBXScriptSignal<(InstanceId, String)>,
}

impl Chat {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            bubble_chat_enabled: true,
            load_default_chat: true,
            blocked_words: Vec::new(),
            chatted: RBXScriptSignal::new("Chatted"),
        }
    }

    pub fn add_blocked_word(&mut self, word: impl Into<String>) {
        self.blocked_words.push(word.into().to_lowercase());
    }

    pub fn filter_string_async(&self, text: &str, _from_user: i64, _to_user: i64) -> String {
        self.filter_string_for_broadcast(text, _from_user)
    }

    pub fn filter_string_for_broadcast(&self, text: &str, _from_user: i64) -> String {
        let mut out = text.to_string();
        for w in &self.blocked_words {
            if !w.is_empty() && out.to_lowercase().contains(w) {
                let hashes = "#".repeat(w.len());
                out = out.replace(w, &hashes);
            }
        }
        out
    }

    pub fn chat(&self, part_or_character: InstanceId, message: &str) {
        self.chatted.fire((part_or_character, message.to_string()));
    }

    pub fn can_user_chat_async(&self, _user_id: i64) -> bool {
        true
    }

    pub fn can_users_chat_async(&self, _user_id_from: i64, _user_id_to: i64) -> bool {
        true
    }
}

impl RobloxService for Chat {
    fn service_name(&self) -> &'static str {
        "Chat"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "BubbleChatEnabled" => Some(PropertyValue::Bool(self.bubble_chat_enabled)),
            "LoadDefaultChat" => Some(PropertyValue::Bool(self.load_default_chat)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "BubbleChatEnabled" {
            if let Some(b) = value.as_bool() {
                self.bubble_chat_enabled = b;
                return true;
            }
        }
        false
    }
}
