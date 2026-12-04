//! UDP-only adapter for Wi-Fi/LAN audio packet reception.
use std::net::{SocketAddr, UdpSocket};
use crate::ports::transport::AudioPacketTransport;
pub struct UdpTransport { pub socket: UdpSocket }
impl AudioPacketTransport for UdpTransport {
    fn receive_audio_packet(&mut self, buffer: &mut [u8]) -> std::io::Result<(usize, SocketAddr)> {
        self.socket.recv_from(buffer)
    }
}
pub type AudioTransport = UdpTransport;
