package io.github.trecoool.mediathingy

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // Called before the page is loaded, so the page always finds it.
  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Browser(this), "browser")
  }
}

/** Opens an address outside: a plain link would load inside the app. */
class Browser(private val activity: Activity) {
  @JavascriptInterface
  fun visit(address: String) = activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(address)))
}
