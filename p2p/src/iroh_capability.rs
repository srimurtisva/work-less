//! # List of network capabilities
//!
//! All operations are combined in a tree of 'Operatins' and 'Outputs'

use crux_core::{Request, capability::Operation};
use facet::Facet;
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum NetworkRequest {
    Start(Request<Start>),
    Connect(Request<Connect>),
    Broadcast(Request<Broadcast>),
}


pub enum NetworkResolution {
    Start {
        request: Request<Start>,
        output: Result<(), NetworkError>,
    },
    Connect {
        request: Request<Connect>,
        output: IrohConnected,
    },
    Broadcast {
        request: Request<Broadcast>,
        output: IrohBroadcasted,
    }
}

pub trait NetworkResolver: Send + Sync{
    fn resolve(&self, resolution: NetworkResolution);
}


#[derive(Facet, Serialize, Deserialize, Clone, Debug)]
#[repr(C)]
pub enum NetworkError {
    FailedToStart,
}

// -----------------
#[derive(Facet, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {}

#[derive(Facet, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Started {}

impl Operation for Start {
    type Output = Result<(),NetworkError>;
}

// -------------------
#[derive(Facet, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connect {
    pub ticket: String,
}

// Ответ на операцию подключения (например, ваш публичный ключ)
#[derive(Facet, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct IrohConnected {
    pub public_key: String,
}

impl Operation for Connect {
    type Output = IrohConnected;
}

// --------------------------
// Операция для рассылки данных
#[derive(Facet, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Broadcast {
    pub data: Vec<u8>,
}

// Ответ на операцию рассылки (например, пустой тип, если не нужен)
#[derive(Facet, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct IrohBroadcasted;

impl Operation for Broadcast {
    type Output = IrohBroadcasted;
}

#[derive(Facet, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrohGetTicket;

#[derive(Facet, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrohTicket {
    pub ticket: String,
}

impl Operation for IrohGetTicket {
    type Output = IrohTicket;
}
