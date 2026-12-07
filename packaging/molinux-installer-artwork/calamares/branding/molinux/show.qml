import QtQuick 2.0;
import calamares.slideshow 1.0;

Presentation {
    id: presentation

    function onActivate() {
        presentation.currentSlide = 0;
    }

    Timer {
        interval: 12000
        running: true
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    Slide {
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                GradientStop { position: 0.0; color: "#4a0d1d" }
                GradientStop { position: 1.0; color: "#8f1a33" }
            }
            Column {
                anchors.centerIn: parent
                width: parent.width * 0.84
                spacing: 18
                Image {
                    anchors.horizontalCenter: parent.horizontalCenter
                    source: "logo.png"
                    height: 92
                    fillMode: Image.PreserveAspectFit
                }
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    color: "#f0a582"
                    font.pixelSize: 24
                    font.bold: true
                    text: "Bienvenido a Molinux 7.0 «Cervantes»"
                    wrapMode: Text.WordWrap
                }
                Text {
                    width: parent.width
                    color: "#ffffff"
                    font.pixelSize: 15
                    lineHeight: 1.4
                    wrapMode: Text.WordWrap
                    text: "La nueva generación del sistema operativo educativo libre de Castilla-La Mancha: escritorio GNOME 50 moderno, soporte completo para equipos escolares y fidelidad a nuestra historia desde Molinux 1.0–6.2."
                }
            }
        }
    }

    Slide {
        Rectangle {
            anchors.fill: parent
            color: "#1e2c43"
            Column {
                anchors.centerIn: parent
                width: parent.width * 0.84
                spacing: 16
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    color: "#f0a582"
                    font.pixelSize: 24
                    font.bold: true
                    text: "Integrado con EducamosCLM, DNIe y Documentación Local"
                    wrapMode: Text.WordWrap
                }
                Text {
                    width: parent.width
                    color: "#f6f6f6"
                    font.pixelSize: 15
                    lineHeight: 1.45
                    wrapMode: Text.WordWrap
                    text: "• Acceso directo al portal oficial EducamosCLM y Portal de Educación de la JCCM.\n• Soporte nativo para DNIe y certificados electrónicos con OpenSC PKCS#11 y Sinadura PDF.\n• Guía local del estudiante, robótica y recetas clásicas de Molinux disponibles sin conexión."
                }
            }
        }
    }

    Slide {
        Rectangle {
            anchors.fill: parent
            color: "#493127"
            Column {
                anchors.centerIn: parent
                width: parent.width * 0.84
                spacing: 16
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    color: "#f0a582"
                    font.pixelSize: 24
                    font.bold: true
                    text: "Robótica, Digitalización, Ciencia y Control de Aula"
                    wrapMode: Text.WordWrap
                }
                Text {
                    width: parent.width
                    color: "#ffffff"
                    font.pixelSize: 15
                    lineHeight: 1.45
                    wrapMode: Text.WordWrap
                    text: "Incluye GIMP 3, Inkscape, Thonny, Arduino, Fritzing, OpenSCAD, Audacity, GeoGebra, Dr. Geo, Leibnitz, i2e, Gonvert, Kard, Hot Potatoes, suite de aula TCOS-NG y Modo Protegido opcional para administradores."
                }
            }
        }
    }
}
