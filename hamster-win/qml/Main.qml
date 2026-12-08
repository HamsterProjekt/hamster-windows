// SPDX-License-Identifier: GPL-3.0-or-later
// WP0 build spike: an empty Kirigami window that uses one Rust object.
import QtQuick
import org.kde.kirigami as Kirigami
import io.github.HamsterProjekt.Hamster

Kirigami.ApplicationWindow {
    id: root

    readonly property bool smokeTest: Qt.application.arguments.indexOf("--smoke-test") >= 0

    title: "Hamster"
    width: Kirigami.Units.gridUnit * 24
    height: Kirigami.Units.gridUnit * 16

    Spike {
        id: spike
    }

    pageStack.initialPage: Kirigami.Page {
        title: "Hamster for Windows"

        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4
            text: spike.greet("Windows")
            explanation: "Kirigami " + (Kirigami.Settings.isMobile ? "mobile" : "desktop")
                         + " · " + spike.backend
        }
    }

    // --smoke-test: report and quit after the first frame;
    // exit 3 if no frame comes within 15 seconds.
    onFrameSwapped: {
        if (smokeTest) {
            console.info("smoke test:", spike.greet("Windows"), "|", spike.backend);
            Qt.exit(0);
        }
    }

    Timer {
        running: root.smokeTest
        interval: 15000
        onTriggered: {
            console.error("smoke test: no frame within 15 s");
            Qt.exit(3);
        }
    }
}
