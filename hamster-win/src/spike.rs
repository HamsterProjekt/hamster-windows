// SPDX-License-Identifier: GPL-3.0-or-later
//! WP0 build spike: one QObject with a property and a method, used from QML.
//! It proves the Rust–Qt bridge works; it is replaced by `bus`, `settings`
//! and `app` in WP3.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, backend)]
        type Spike = super::SpikeRust;

        /// Returns a greeting made in Rust.
        #[qinvokable]
        fn greet(self: &Spike, name: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;

pub struct SpikeRust {
    backend: QString,
}

impl Default for SpikeRust {
    fn default() -> Self {
        Self {
            backend: QString::from(format!("Rust {}", env!("CARGO_PKG_VERSION")).as_str()),
        }
    }
}

impl qobject::Spike {
    pub fn greet(&self, name: &QString) -> QString {
        QString::from(format!("Hello, {name}, from Rust").as_str())
    }
}
