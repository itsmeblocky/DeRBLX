use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static NEXT_CONNECTION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct RBXScriptConnection {
    id: u64,
    connected: Arc<AtomicBool>,
}

impl fmt::Debug for RBXScriptConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RBXScriptConnection")
            .field("id", &self.id)
            .field("Connected", &self.is_connected())
            .finish()
    }
}

impl RBXScriptConnection {
    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    pub fn disconnect(&self) {
        self.connected.store(false, Ordering::SeqCst);
    }
}

struct Listener<T> {
    #[allow(dead_code)]
    id: u64,
    connected: Arc<AtomicBool>,
    once: bool,
    callback: Box<dyn FnMut(&T) + Send + 'static>,
}

pub struct RBXScriptSignal<T: Clone + Send + 'static> {
    name: String,
    listeners: Arc<Mutex<Vec<Listener<T>>>>,
    last_fired: Arc<Mutex<Option<T>>>,
    fire_count: Arc<AtomicU64>,
}

impl<T: Clone + Send + 'static> Clone for RBXScriptSignal<T> {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            listeners: Arc::clone(&self.listeners),
            last_fired: Arc::clone(&self.last_fired),
            fire_count: Arc::clone(&self.fire_count),
        }
    }
}

impl<T: Clone + Send + 'static> Default for RBXScriptSignal<T> {
    fn default() -> Self {
        Self::new("Signal")
    }
}

impl<T: Clone + Send + 'static> fmt::Debug for RBXScriptSignal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RBXScriptSignal")
            .field("name", &self.name)
            .field("connections", &self.connection_count())
            .field("fire_count", &self.fire_count())
            .finish()
    }
}

impl<T: Clone + Send + 'static> RBXScriptSignal<T> {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            listeners: Arc::new(Mutex::new(Vec::new())),
            last_fired: Arc::new(Mutex::new(None)),
            fire_count: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn connect<F>(&self, callback: F) -> RBXScriptConnection
    where
        F: FnMut(&T) + Send + 'static,
    {
        self.register(callback, false)
    }

    pub fn once<F>(&self, callback: F) -> RBXScriptConnection
    where
        F: FnMut(&T) + Send + 'static,
    {
        self.register(callback, true)
    }

    fn register<F>(&self, callback: F, once: bool) -> RBXScriptConnection
    where
        F: FnMut(&T) + Send + 'static,
    {
        let id = NEXT_CONNECTION_ID.fetch_add(1, Ordering::SeqCst);
        let connected = Arc::new(AtomicBool::new(true));
        let conn = RBXScriptConnection {
            id,
            connected: Arc::clone(&connected),
        };
        if let Ok(mut guard) = self.listeners.lock() {
            guard.push(Listener {
                id,
                connected,
                once,
                callback: Box::new(callback),
            });
        }
        conn
    }

    pub fn fire(&self, payload: T) {
        self.fire_count.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut last) = self.last_fired.lock() {
            *last = Some(payload.clone());
        }
        if let Ok(mut guard) = self.listeners.lock() {
            guard.retain(|l| l.connected.load(Ordering::SeqCst));
            for listener in guard.iter_mut() {
                if listener.connected.load(Ordering::SeqCst) {
                    (listener.callback)(&payload);
                    if listener.once {
                        listener.connected.store(false, Ordering::SeqCst);
                    }
                }
            }
            guard.retain(|l| l.connected.load(Ordering::SeqCst));
        }
    }

    pub fn last_value(&self) -> Option<T> {
        self.last_fired.lock().ok().and_then(|g| g.clone())
    }

    pub fn fire_count(&self) -> u64 {
        self.fire_count.load(Ordering::SeqCst)
    }

    pub fn connection_count(&self) -> usize {
        self.listeners
            .lock()
            .map(|g| {
                g.iter()
                    .filter(|l| l.connected.load(Ordering::SeqCst))
                    .count()
            })
            .unwrap_or(0)
    }

    pub fn disconnect_all(&self) {
        if let Ok(mut guard) = self.listeners.lock() {
            for listener in guard.iter() {
                listener.connected.store(false, Ordering::SeqCst);
            }
            guard.clear();
        }
    }
}
