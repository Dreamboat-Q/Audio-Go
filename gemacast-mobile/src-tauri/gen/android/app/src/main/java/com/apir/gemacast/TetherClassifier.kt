package com.apir.gemacast

/**
 * Detects a phone-hosted Wi-Fi hotspot when Android reports the upstream
 * (often cellular) network as the active network. This keeps hotspot discovery
 * available without treating USB/RNDIS or Ethernet interfaces as supported
 * phone-to-PC transports.
 */
object TetherClassifier {
    data class Iface(val name: String, val ipv4: List<String>)

    enum class Tether { HOTSPOT, NONE }

    private const val HOTSPOT_SUBNET = "192.168.43."

    private fun isSoftApName(name: String): Boolean {
        val n = name.lowercase()
        return n.startsWith("ap") || n.contains("softap") || n.contains("swlan") || n.contains("p2p")
    }

    fun classify(interfaces: List<Iface>): Tether {
        for (iface in interfaces) {
            if (iface.ipv4.isEmpty()) continue
            if (iface.ipv4.any { it.startsWith(HOTSPOT_SUBNET) } || isSoftApName(iface.name)) {
                return Tether.HOTSPOT
            }
        }
        return Tether.NONE
    }
}
