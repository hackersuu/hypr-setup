import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Services.SystemTray
import "."

ShellRoot {
    id: root

    property int cpuPct: 0
    property string cpuTemp: "?"
    property int ramPct: 0
    property int gpuPct: 0
    property string gpuTemp: "?"
    property int vramPct: 0
    property int volPct: 0
    property bool volMuted: false
    property string netLabel: "Bağlantı yok"
    property bool calOpen: false
    property string weatherText: "Hava durumu yükleniyor..."
    property int calYear: new Date().getFullYear()
    property int calMonth: new Date().getMonth()

    function monthNameTr(m) {
        return ["Ocak","Şubat","Mart","Nisan","Mayıs","Haziran","Temmuz","Ağustos","Eylül","Ekim","Kasım","Aralık"][m] || "";
    }

    function buildDays(y, m) {
        const first = new Date(y, m, 1);
        const startOffset = (first.getDay() + 6) % 7; // Monday = 0
        const daysInMonth = new Date(y, m + 1, 0).getDate();
        const prevDays = new Date(y, m, 0).getDate();
        const arr = [];
        for (let i = startOffset - 1; i >= 0; i--) arr.push({ d: prevDays - i, cur: false });
        for (let d = 1; d <= daysInMonth; d++) arr.push({ d: d, cur: true });
        while (arr.length < 42) arr.push({ d: arr.length - startOffset - daysInMonth + 1, cur: false });
        return arr;
    }

    Process {
        id: weatherProc
        command: ["curl", "-fsSL", "--max-time", "4", "https://wttr.in/?format=%c+%t+%C&lang=tr"]
        stdout: SplitParser {
            onRead: data => {
                const s = data.trim();
                if (s.length > 0) root.weatherText = s;
            }
        }
    }

    Timer {
        interval: 900000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: weatherProc.running = true
    }

    Process {
        id: statsProc
        command: ["/home/hacker_su/.config/hypr/hypr-tools", "stats"]
        stdout: SplitParser {
            onRead: data => {
                const p = data.trim().split("|");
                if (p.length >= 9) {
                    root.cpuPct = parseInt(p[0]) || 0;
                    root.cpuTemp = p[1];
                    root.ramPct = parseInt(p[2]) || 0;
                    root.gpuPct = parseInt(p[3]) || 0;
                    root.gpuTemp = p[4];
                    root.vramPct = parseInt(p[5]) || 0;
                    root.volPct = parseInt(p[6]) || 0;
                    root.volMuted = (p[7] === "1");
                    root.netLabel = p[8];
                }
            }
        }
    }

    Timer {
        interval: 2000
        running: true
        repeat: true
        triggeredOnStart: true
        onTriggered: statsProc.running = true
    }

    SystemClock {
        id: clock
        precision: SystemClock.Minutes
    }

    Variants {
        model: Quickshell.screens

        PanelWindow {
            id: bar
            required property var modelData
            screen: modelData

            anchors {
                top: true
                left: true
                right: true
            }
            margins {
                top: 6
                left: 8
                right: 8
            }
            implicitHeight: 34
            color: "transparent"

            component Pill: Rectangle {
                default property alias content: inner.data
                property color borderColor: Colors.brd
                property color fillColor: Colors.bg
                property real fillRatio: 0.0
                property int padH: 12

                implicitHeight: 34
                implicitWidth: inner.implicitWidth + padH * 2
                radius: 8
                color: fillColor
                border.width: 1
                border.color: borderColor
                clip: true

                Rectangle {
                    visible: parent.fillRatio > 0
                    anchors {
                        left: parent.left
                        top: parent.top
                        bottom: parent.bottom
                        margins: 1
                    }
                    width: Math.max(0, (parent.width - 2) * Math.max(0, Math.min(1, parent.fillRatio)))
                    radius: Math.max(0, parent.radius - 1)
                    color: Colors.fill
                    opacity: 0.65
                }

                RowLayout {
                    id: inner
                    anchors.centerIn: parent
                    spacing: 6
                }
            }

            RowLayout {
                anchors.fill: parent
                spacing: 6

                // Clock pill
                Pill {
                    id: clockPill
                    color: (clockMouse.containsMouse || root.calOpen) ? Colors.accent : Colors.bg
                    Text {
                        text: Qt.formatDateTime(clock.date, "HH:mm · dd MMM")
                        color: (clockMouse.containsMouse || root.calOpen) ? Colors.accentFg : Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 13
                        font.bold: true
                    }
                    MouseArea {
                        id: clockMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            root.calOpen = !root.calOpen;
                            if (root.calOpen) {
                                const now = new Date();
                                root.calYear = now.getFullYear();
                                root.calMonth = now.getMonth();
                                weatherProc.running = true;
                            }
                        }
                    }
                }

                // Hyprland workspaces
                Pill {
                    padH: 6
                    RowLayout {
                        spacing: 4
                        Repeater {
                            model: Hyprland.workspaces
                            Rectangle {
                                required property var modelData
                                visible: modelData.id > 0 && modelData.monitor && modelData.monitor.name === bar.screen.name
                                implicitWidth: 24
                                implicitHeight: 24
                                radius: 6
                                color: modelData.active ? Colors.accent : (wsMouse.containsMouse ? Colors.bg2 : "transparent")
                                Text {
                                    anchors.centerIn: parent
                                    text: modelData.name
                                    color: modelData.active ? Colors.accentFg : Colors.fg
                                    font.family: "JetBrainsMono Nerd Font"
                                    font.pixelSize: 12
                                    font.bold: true
                                }
                                MouseArea {
                                    id: wsMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: modelData.activate()
                                }
                            }
                        }
                    }
                }

                Item { Layout.fillWidth: true }

                // Tray icons
                Pill {
                    visible: SystemTray.items.values.length > 0
                    padH: 8
                    RowLayout {
                        spacing: 6
                        Repeater {
                            model: SystemTray.items
                            Image {
                                required property var modelData
                                source: modelData.icon
                                sourceSize.width: 16
                                sourceSize.height: 16
                                Layout.preferredWidth: 16
                                Layout.preferredHeight: 16
                                Layout.maximumWidth: 16
                                Layout.maximumHeight: 16
                                fillMode: Image.PreserveAspectFit
                                MouseArea {
                                    anchors.fill: parent
                                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                                    onClicked: mouse => {
                                        if (mouse.button === Qt.RightButton && modelData.hasMenu) {
                                            modelData.display(bar, mouse.x, mouse.y);
                                        } else {
                                            modelData.activate();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Network
                Pill {
                    color: netMouse.containsMouse ? Colors.bg2 : Colors.bg
                    Text {
                        text: root.netLabel
                        color: Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 13
                        font.bold: true
                    }
                    MouseArea {
                        id: netMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: Quickshell.execDetached(["/home/hacker_su/.config/hypr/hypr-tools", "wifi"])
                    }
                }

                // Volume
                Pill {
                    fillRatio: root.volMuted ? 0 : (root.volPct / 100.0)
                    Text {
                        text: root.volMuted ? "Sessiz" : ("Ses " + root.volPct + "%")
                        color: root.volMuted ? Colors.fgDim : Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 13
                        font.bold: true
                    }
                    MouseArea {
                        anchors.fill: parent
                        acceptedButtons: Qt.LeftButton | Qt.RightButton
                        onClicked: mouse => {
                            if (mouse.button === Qt.RightButton) {
                                Quickshell.execDetached(["wpctl", "set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
                            } else {
                                Quickshell.execDetached(["pavucontrol"]);
                            }
                            statsProc.running = true;
                        }
                        onWheel: wheel => {
                            if (wheel.angleDelta.y > 0) {
                                Quickshell.execDetached(["wpctl", "set-volume", "-l", "1", "@DEFAULT_AUDIO_SINK@", "5%+"]);
                            } else {
                                Quickshell.execDetached(["wpctl", "set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]);
                            }
                            statsProc.running = true;
                        }
                    }
                }

                // CPU + Temp + RAM
                Pill {
                    fillColor: Colors.bg2
                    padH: 4
                    RowLayout {
                        spacing: 4
                        Pill {
                            implicitHeight: 28
                            borderColor: "transparent"
                            fillRatio: root.cpuPct / 100.0
                            Text {
                                text: root.cpuTemp !== "" ? ("CPU " + root.cpuPct + "% · " + root.cpuTemp) : ("CPU " + root.cpuPct + "%")
                                color: Colors.fg
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 13
                                font.bold: true
                            }
                        }
                        Pill {
                            implicitHeight: 28
                            borderColor: "transparent"
                            fillRatio: root.ramPct / 100.0
                            Text {
                                text: "RAM " + root.ramPct + "%"
                                color: Colors.fg
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 13
                                font.bold: true
                            }
                        }
                    }
                }

                // GPU + Temp + VRAM
                Pill {
                    fillColor: Colors.bg2
                    padH: 4
                    RowLayout {
                        spacing: 4
                        Pill {
                            implicitHeight: 28
                            borderColor: "transparent"
                            fillRatio: root.gpuPct / 100.0
                            Text {
                                text: "GPU " + root.gpuPct + "% · " + root.gpuTemp
                                color: Colors.fg
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 13
                                font.bold: true
                            }
                        }
                        Pill {
                            implicitHeight: 28
                            borderColor: "transparent"
                            fillRatio: root.vramPct / 100.0
                            Text {
                                text: "VRAM " + root.vramPct + "%"
                                color: Colors.fg
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 13
                                font.bold: true
                            }
                        }
                    }
                }

                // Tema button
                Pill {
                    color: temaMouse.containsMouse ? Colors.accent : Colors.bg
                    Text {
                        text: "Tema"
                        color: temaMouse.containsMouse ? Colors.accentFg : Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 13
                        font.bold: true
                    }
                    MouseArea {
                        id: temaMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: Quickshell.execDetached(["/home/hacker_su/.config/hypr/hypr-tools", "tema-menu"])
                    }
                }

                // Panel button
                Pill {
                    color: panelMouse.containsMouse ? Colors.accent : Colors.bg
                    Text {
                        text: "Panel"
                        color: panelMouse.containsMouse ? Colors.accentFg : Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 13
                        font.bold: true
                    }
                    MouseArea {
                        id: panelMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: Quickshell.execDetached(["swaync-client", "-t", "-sw"])
                    }
                }
            }
        }
    }

    // Calendar & Weather Popup on primary screen
    PanelWindow {
        visible: root.calOpen
        screen: Quickshell.screens[0]
        exclusionMode: ExclusionMode.Ignore
        anchors { top: true; left: true }
        margins { top: 46; left: 8 }
        implicitWidth: 300
        implicitHeight: 325
        color: "transparent"

        Rectangle {
            anchors.fill: parent
            radius: 16
            color: Colors.bg
            border.width: 2
            border.color: Colors.accent

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10

                // Month header
                RowLayout {
                    Layout.fillWidth: true
                    Rectangle {
                        implicitWidth: 28; implicitHeight: 28; radius: 8
                        color: prevM.containsMouse ? Colors.accent : Colors.bg2
                        Text { anchors.centerIn: parent; text: "‹"; color: prevM.containsMouse ? Colors.accentFg : Colors.fg; font.pixelSize: 16; font.bold: true }
                        MouseArea {
                            id: prevM; anchors.fill: parent; hoverEnabled: true
                            onClicked: {
                                if (root.calMonth === 0) { root.calMonth = 11; root.calYear -= 1; }
                                else { root.calMonth -= 1; }
                            }
                        }
                    }
                    Text {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        text: root.monthNameTr(root.calMonth) + " " + root.calYear
                        color: Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 14
                        font.bold: true
                    }
                    Rectangle {
                        implicitWidth: 28; implicitHeight: 28; radius: 8
                        color: nextM.containsMouse ? Colors.accent : Colors.bg2
                        Text { anchors.centerIn: parent; text: "›"; color: nextM.containsMouse ? Colors.accentFg : Colors.fg; font.pixelSize: 16; font.bold: true }
                        MouseArea {
                            id: nextM; anchors.fill: parent; hoverEnabled: true
                            onClicked: {
                                if (root.calMonth === 11) { root.calMonth = 0; root.calYear += 1; }
                                else { root.calMonth += 1; }
                            }
                        }
                    }
                }

                // Weekday headers
                GridLayout {
                    Layout.fillWidth: true
                    columns: 7
                    columnSpacing: 4
                    rowSpacing: 4
                    Repeater {
                        model: ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"]
                        Text {
                            required property string modelData
                            Layout.fillWidth: true
                            horizontalAlignment: Text.AlignHCenter
                            text: modelData
                            color: Colors.accent
                            font.family: "JetBrainsMono Nerd Font"
                            font.pixelSize: 11
                            font.bold: true
                        }
                    }
                }

                // Days grid
                GridLayout {
                    Layout.fillWidth: true
                    columns: 7
                    columnSpacing: 4
                    rowSpacing: 4
                    Repeater {
                        model: root.buildDays(root.calYear, root.calMonth)
                        Rectangle {
                            required property var modelData
                            readonly property var now: new Date()
                            readonly property bool isToday: modelData.cur && root.calYear === now.getFullYear() && root.calMonth === now.getMonth() && modelData.d === now.getDate()
                            Layout.fillWidth: true
                            implicitHeight: 26
                            radius: 7
                            color: isToday ? Colors.accent : "transparent"
                            Text {
                                anchors.centerIn: parent
                                text: modelData.d
                                color: isToday ? Colors.accentFg : (modelData.cur ? Colors.fg : Colors.fgDim)
                                opacity: modelData.cur ? 1.0 : 0.4
                                font.family: "JetBrainsMono Nerd Font"
                                font.pixelSize: 12
                                font.bold: isToday
                            }
                        }
                    }
                }

                // Weather bar
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 36
                    radius: 10
                    color: Colors.bg2
                    Text {
                        anchors.centerIn: parent
                        text: root.weatherText
                        color: Colors.fg
                        font.family: "JetBrainsMono Nerd Font"
                        font.pixelSize: 12
                        font.bold: true
                        elide: Text.ElideRight
                        width: parent.width - 16
                        horizontalAlignment: Text.AlignHCenter
                    }
                }
            }
        }
    }
}
