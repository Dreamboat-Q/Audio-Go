package com.apir.gemacast

/**
 * Detects a phone-hosted Wi-Fi hotspot when Android reports the upstream
 * (often cellular) network as the active network. This keeps hotspot discovery
 * available without treating non-Wi-Fi interfaces as hotspot sources.
 */
object WifiHotspotClassifier {
    data class Iface(val name: String, val ipv4: List<String>)

    enum class State { HOTSPOT, NONE }

    private const val HOTSPOT_SUBNET = "192.168.43."

    private fun isSoftApName(name: String): Boolean {
        val n = name.lowercase()
        return n.startsWith("ap") || n.contains("softap") || n.contains("swlan")
    }

    fun classify(interfaces: List<Iface>): State {
        for (iface in interfaces) {
            if (iface.ipv4.isEmpty()) continue
            if (iface.ipv4.any { it.startsWith(HOTSPOT_SUBNET) } || isSoftApName(iface.name)) {
                return State.HOTSPOT
            }
        }
        return State.NONE
    }
}
