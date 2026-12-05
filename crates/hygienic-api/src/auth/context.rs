use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum Actor {
    Anonymous,
    User {
        user_id: Uuid,
        role: Option<String>,
        vendor_id: Option<Uuid>,
        specialist_id: Option<Uuid>,
    },
    Agent {
        owner_user_id: Uuid,
        agent_id: Uuid,
        role: String,
    },
    System,
}

#[derive(Debug, Clone)]
pub struct RequestContext {
    pub request_id: Uuid,
    pub actor: Actor,
}

impl RequestContext {
    pub fn anonymous(request_id: Uuid) -> Self {
        Self {
            request_id,
            actor: Actor::Anonymous,
        }
    }
    pub fn user_id(&self) -> Option<Uuid> {
        match &self.actor {
            Actor::User { user_id, .. } => Some(*user_id),
            Actor::Agent { owner_user_id, .. } => Some(*owner_user_id),
            _ => None,
        }
    }
    pub fn role_name(&self) -> &'static str {
        match &self.actor {
            Actor::Anonymous => "anonymous",
            Actor::User { .. } => "shopper",
            Actor::Agent { .. } => "shopper",
            Actor::System => "system",
        }
    }
    pub fn agent_id(&self) -> Option<Uuid> {
        match &self.actor {
            Actor::Agent { agent_id, .. } => Some(*agent_id),
            _ => None,
        }
    }
}
