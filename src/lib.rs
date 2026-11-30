#![forbid(unsafe_code)]
//! SigmaOS RustDesk integration: remote desktop session and peer management.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RustDeskError {
    #[error("peer not found: {0}")]
    PeerNotFound(String),
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("connection failed: {0}")]
    ConnectionFailed(String),
    #[error("invalid peer id: {0}")]
    InvalidPeerId(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionState {
    Connecting,
    Connected,
    Disconnected,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustDeskPeer {
    pub peer_id: String,
    pub alias: String,
    pub host: String,
    pub last_connected: Option<String>,
    pub is_favorite: bool,
}

impl RustDeskPeer {
    pub fn new(peer_id: &str, alias: &str, host: &str) -> Result<Self, RustDeskError> {
        if peer_id.len() < 6 {
            return Err(RustDeskError::InvalidPeerId(format!(
                "peer_id '{}' too short (min 6 chars)",
                peer_id
            )));
        }
        Ok(Self {
            peer_id: peer_id.to_string(),
            alias: alias.to_string(),
            host: host.to_string(),
            last_connected: None,
            is_favorite: false,
        })
    }
    pub fn mark_favorite(&mut self) {
        self.is_favorite = true;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteSession {
    pub session_id: String,
    pub peer_id: String,
    pub state: SessionState,
    pub encrypted: bool,
}

impl RemoteSession {
    pub fn new(session_id: &str, peer_id: &str) -> Self {
        Self {
            session_id: session_id.to_string(),
            peer_id: peer_id.to_string(),
            state: SessionState::Connecting,
            encrypted: true,
        }
    }
    pub fn connect(&mut self) {
        self.state = SessionState::Connected;
    }
    pub fn disconnect(&mut self) {
        self.state = SessionState::Disconnected;
    }
    pub fn is_active(&self) -> bool {
        self.state == SessionState::Connected
    }
}

pub struct RustDeskManager {
    peers: Vec<RustDeskPeer>,
    sessions: Vec<RemoteSession>,
}

impl RustDeskManager {
    pub fn new() -> Self {
        Self {
            peers: Vec::new(),
            sessions: Vec::new(),
        }
    }
    pub fn add_peer(&mut self, p: RustDeskPeer) {
        self.peers.push(p);
    }
    pub fn get_peer(&self, peer_id: &str) -> Result<&RustDeskPeer, RustDeskError> {
        self.peers
            .iter()
            .find(|p| p.peer_id == peer_id)
            .ok_or_else(|| RustDeskError::PeerNotFound(peer_id.to_string()))
    }
    pub fn start_session(&mut self, session: RemoteSession) -> Result<(), RustDeskError> {
        if !self.peers.iter().any(|p| p.peer_id == session.peer_id) {
            return Err(RustDeskError::PeerNotFound(session.peer_id.clone()));
        }
        self.sessions.push(session);
        Ok(())
    }
    pub fn active_sessions(&self) -> Vec<&RemoteSession> {
        self.sessions.iter().filter(|s| s.is_active()).collect()
    }
    pub fn favorite_peers(&self) -> Vec<&RustDeskPeer> {
        self.peers.iter().filter(|p| p.is_favorite).collect()
    }
}

impl Default for RustDeskManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_peer_and_get_aaa() {
        // Arrange
        let mut mgr = RustDeskManager::new();
        let peer = RustDeskPeer::new("123456", "Home PC", "192.168.1.100").unwrap();
        // Act
        mgr.add_peer(peer);
        let p = mgr.get_peer("123456").unwrap();
        // Assert
        assert_eq!(p.alias, "Home PC");
        assert!(!p.is_favorite); // new peer should not be a favorite by default
    }
    #[test]
    fn test_session_connect_aaa() {
        // Arrange
        let mut mgr = RustDeskManager::new();
        mgr.add_peer(RustDeskPeer::new("789012", "Work Server", "10.0.0.5").unwrap());
        let mut session = RemoteSession::new("sess-1", "789012");
        session.connect();
        // Act
        mgr.start_session(session).unwrap();
        // Assert
        assert_eq!(mgr.active_sessions().len(), 1);
    }
    #[test]
    fn test_invalid_peer_id_aaa() {
        // Arrange / Act
        let result = RustDeskPeer::new("abc", "Short", "localhost");
        // Assert
        assert!(matches!(result, Err(RustDeskError::InvalidPeerId(_))));
    }
    #[test]
    fn test_session_peer_not_found_aaa() {
        // Arrange
        let mut mgr = RustDeskManager::new();
        let session = RemoteSession::new("s1", "unknown-peer");
        // Act
        let result = mgr.start_session(session);
        // Assert
        assert!(matches!(result, Err(RustDeskError::PeerNotFound(_))));
    }

    #[test]
    fn test_mark_favorite_peer_aaa() {
        // Arrange
        let mut p = RustDeskPeer::new("peer123", "NAS", "192.168.1.10").unwrap();
        // Act
        p.mark_favorite();
        // Assert
        assert!(p.is_favorite);
    }

    #[test]
    fn test_session_disconnect_not_active_aaa() {
        // Arrange
        let mut s = RemoteSession::new("sess-9", "peer123");
        s.connect();
        // Act
        s.disconnect();
        // Assert
        assert!(!s.is_active());
        assert_eq!(s.state, SessionState::Disconnected);
    }

    #[test]
    fn test_favorite_peers_filter_aaa() {
        // Arrange
        let mut mgr = RustDeskManager::new();
        let mut fav = RustDeskPeer::new("favpeer", "Fav", "h").unwrap();
        fav.mark_favorite();
        mgr.add_peer(fav);
        mgr.add_peer(RustDeskPeer::new("normpeer", "Norm", "h").unwrap());
        // Act / Assert
        assert_eq!(mgr.favorite_peers().len(), 1);
    }

    #[test]
    fn test_session_encrypted_and_connecting_initially_aaa() {
        // Arrange / Act
        let s = RemoteSession::new("s1", "peer123");
        // Assert
        assert!(s.encrypted);
        assert_eq!(s.state, SessionState::Connecting);
    }

    #[test]
    fn test_peer_last_connected_initially_none_aaa() {
        // Arrange / Act
        let p = RustDeskPeer::new("peer999", "TV", "h").unwrap();
        // Assert
        assert!(p.last_connected.is_none());
    }
}
