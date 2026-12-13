package dev.dioxus.main

import android.os.Bundle
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat

// A palavra 'in' no pacote 'in.twolp.mandu' é uma keyword reservada na gramática Kotlin.
// O escape com crases (`in`) é estritamente obrigatório pela especificação da linguagem
// para evitar erros de compilação em typealias e declarações de topo.
typealias BuildConfig = `in`.twolp.mandu.BuildConfig

class MainActivity : WryActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        val controller = WindowInsetsControllerCompat(window, window.decorView)
        controller.hide(WindowInsetsCompat.Type.systemBars())
        controller.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    }
}
