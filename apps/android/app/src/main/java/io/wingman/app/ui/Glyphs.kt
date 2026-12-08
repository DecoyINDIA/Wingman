package io.wingman.app.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.dp

/**
 * Wingman's own glyph set. Drawn on a 24 unit grid with a 1.7 unit round
 * stroke, so every glyph shares one hand. Navigation glyphs carry the
 * product's metaphors: the pair (companion), the cairn (memory: stones set
 * down so a path is remembered), the turning dial (reminders) and the ledger
 * (activity). Masters live in docs/design/icons.json.
 */
object Glyphs {
    private fun filled(name: String, path: String) = ImageVector.Builder(name, 24.dp, 24.dp, 24f, 24f)
        .addPath(pathData = addPathNodes(path), fill = SolidColor(Color.Black)).build()

    private fun stroked(name: String, path: String) = ImageVector.Builder(name, 24.dp, 24.dp, 24f, 24f).addPath(
        pathData = addPathNodes(path), stroke = SolidColor(Color.Black), strokeLineWidth = 1.7f,
        strokeLineCap = StrokeCap.Round, strokeLineJoin = StrokeJoin.Round
    ).build()

    val Companion = filled("companion",
        "M9.6 4.6C13.4 4.6 15.8 7.4 15.8 11.4C15.8 15.6 13.2 18.9 9.4 18.9C5.7 18.9 3.3 16.1 3.3 12.2C3.3 7.9 5.9 4.6 9.6 4.6Z" +
            "M19.1 10.2C20.6 10.5 21.3 12.2 20.9 14.4C20.5 16.6 19.3 18.2 17.8 17.9C16.7 17.7 16.4 16.6 16.8 15.2C17.2 13.8 17.3 12.6 17.6 11.5C17.9 10.7 18.4 10.1 19.1 10.2Z")
    val Memory = stroked("memory",
        "M5 17.2c0-1.6 3.1-2.7 7-2.7s7 1.1 7 2.7s-3.1 2.6-7 2.6s-7-1-7-2.6z" +
            "M7.5 11.2c0-1.4 2-2.4 4.5-2.4s4.6 1 4.6 2.4s-2.1 2.2-4.6 2.2s-4.5-0.8-4.5-2.2z" +
            "M10 6.2c0-1.1 0.9-1.9 2.1-1.9s2 0.8 2 1.9s-0.9 1.7-2 1.7s-2.1-0.6-2.1-1.7z")
    val Reminders = stroked("reminders", "M19 12a7 7 0 1 1-2.05-4.95M12 8.5v3.5l2.3 1.6M19 5.5v3h-3")
    val Activity = stroked("activity", "M5 6.5h3M5 12h3M5 17.5h3M11 6.5h8M11 12h5.5M11 17.5h7")
    val Settings = stroked("settings", "M4.5 8h9M17.5 8h2M4.5 16h2M10.5 16h9M15.5 5.8v4.4M8.5 13.8v4.4")
    val Send = stroked("send", "M12 18.5V6M6.8 11.2L12 6l5.2 5.2")
    val Stop = stroked("stop", "M8 7.5h8a0.5 0.5 0 0 1 0.5 0.5v8a0.5 0.5 0 0 1-0.5 0.5H8a0.5 0.5 0 0 1-0.5-0.5V8a0.5 0.5 0 0 1 0.5-0.5z")
    val Add = stroked("add", "M12 5.5v13M5.5 12h13")
    val Search = stroked("search", "M10.8 16.6a5.8 5.8 0 1 0 0-11.6a5.8 5.8 0 0 0 0 11.6zM15 15l4.5 4.5")
    val Edit = stroked("edit", "M5.5 18.5l1-4l8.8-8.8a1.4 1.4 0 0 1 2 0l1 1a1.4 1.4 0 0 1 0 2L9.5 17.5l-4 1zM13.5 7.5l3 3")
    val Delete = stroked("delete", "M5.5 7.5h13M10 5h4M7.5 7.5l0.8 10.6a1.5 1.5 0 0 0 1.5 1.4h4.4a1.5 1.5 0 0 0 1.5-1.4l0.8-10.6")
    val Back = stroked("back", "M19 12H6M11 7l-5 5l5 5")
    val Close = stroked("close", "M7 7l10 10M17 7L7 17")
    val History = stroked("history", "M5 12a7 7 0 1 0 2.05-4.95M5 5.5v3h3M12 8.5v3.5l2.5 1.5")
    val Pin = stroked("pin", "M12 20.5v-5M8 15.5h8l-1.2-3.4V6.5h1.2V4.5H8v2h1.2v5.6z")
    val Forward = stroked("forward", "M10 7l5 5l-5 5")
    val Lock = stroked("lock", "M7 10.5h10a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1v-6.5a1 1 0 0 1 1-1zM9 10.5V8a3 3 0 0 1 6 0v2.5")
}
