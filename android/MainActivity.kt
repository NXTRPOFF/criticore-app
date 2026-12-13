package dev.dioxus.main

import android.content.Intent
import android.os.Bundle
import java.io.File

typealias BuildConfig = cc.criticore.app.BuildConfig

/**
 * Wie die dx-Vorlage, nur dass ein Deep Link (cc.criticore.app://login-callback?…) in
 * files/deeplink.json landet. Die Rust-Seite liest die Datei (src/oauth.rs) und löscht sie.
 * So braucht es kein JNI, und der Link überlebt auch, wenn Android die App beendet hat.
 */
class MainActivity : WryActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        keepDeepLink(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        keepDeepLink(intent)
    }

    private fun keepDeepLink(intent: Intent?) {
        val link = intent?.dataString ?: return
        if (!link.startsWith("cc.criticore.app://login-callback")) return
        File(filesDir, "deeplink.json").writeText(link)
    }
}
