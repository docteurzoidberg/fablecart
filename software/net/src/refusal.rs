//! A site may refuse a file before it has all of it, then close: the sending fails, but the explanation is already there. The library would lose it.

use ureq::{Agent, Error, config::Config, unversioned::{resolver::DefaultResolver, transport::{Buffers, ConnectProxyConnector, ConnectionDetails, Connector, NextTimeout, RustlsConnector, TcpConnector, Transport}}};

/// The usual way to the other side, with `Patient` under the encryption.
pub fn agent(config: Config) -> Agent {
    let way = ().chain(ConnectProxyConnector::default()).chain(TcpConnector::default()).chain(Patient).chain(RustlsConnector::default());
    Agent::with_parts(config, way, DefaultResolver::default())
}

#[derive(Debug)]
struct Patient;

/// Once a sending has failed, nothing more is sent: the answer alone tells what happened, and without one it is a failure as before.
#[derive(Debug)]
struct Line<T> {
    inner: T,
    closed: bool,
}

impl<T: Transport> Connector<T> for Patient {
    type Out = Line<T>;

    fn connect(&self, _: &ConnectionDetails, chained: Option<T>) -> Result<Option<Line<T>>, Error> {
        Ok(chained.map(|inner| Line { inner, closed: false }))
    }
}

impl<T: Transport> Transport for Line<T> {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), Error> {
        if self.closed {
            return Ok(());
        }
        match self.inner.transmit_output(amount, timeout) {
            Err(Error::Io(_)) => {
                self.closed = true;
                Ok(())
            }
            other => other,
        }
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, Error> {
        self.inner.await_input(timeout)
    }

    fn is_open(&mut self) -> bool {
        !self.closed && self.inner.is_open()
    }

    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}
