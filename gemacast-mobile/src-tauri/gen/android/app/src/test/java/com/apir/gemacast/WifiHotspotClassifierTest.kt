package com.apir.gemacast

import com.apir.gemacast.WifiHotspotClassifier.Iface
import com.apir.gemacast.WifiHotspotClassifier.State
import org.junit.Assert.assertEquals
import org.junit.Test

class WifiHotspotClassifierTest {
    @Test
    fun hotspotSubnetIsRecognisedAsWireless() {
        assertEquals(
            State.HOTSPOT,
            WifiHotspotClassifier.classify(listOf(Iface("ap0", listOf("192.168.43.1")))),
        )
    }

    @Test
    fun vendorSoftApNamesAreRecognisedWhenSubnetIsRandomised() {
        for (name in listOf("ap0", "softap0", "swlan0", "p2p0")) {
            assertEquals(
                "$name should classify as HOTSPOT",
                Tether.HOTSPOT,
                WifiHotspotClassifier.classify(listOf(Iface(name, listOf("10.42.7.1")))),
            )
        }
    }

    @Test
    fun ordinaryClientInterfacesAreNotTethering() {
        assertEquals(
            State.NONE,
            WifiHotspotClassifier.classify(
                listOf(
                    Iface("wlan0", listOf("192.168.1.70")),
                    Iface("lo", listOf("127.0.0.1")),
                    Iface("rmnet_data0", listOf("10.114.7.22")),
                ),
            ),
        )
    }

    @Test
    fun interfacesWithoutAnAddressAreIgnored() {
        assertEquals(Tether.NONE, WifiHotspotClassifier.classify(listOf(Iface("ap0", emptyList()))))
    }

    @Test
    fun anEmptyInterfaceListIsNotTethering() {
        assertEquals(Tether.NONE, WifiHotspotClassifier.classify(emptyList()))
    }
}
