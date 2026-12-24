package app.nexo.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.nexo.R
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Hace lo que pide la persona y cuenta en una línea si ha salido mal. */
class Act(private val scope: CoroutineScope, private val haptic: HapticFeedback) {
    class Message(val text: String, val bad: Boolean)

    var message by mutableStateOf<Message?>(null)
        private set

    fun say(text: String, bad: Boolean = false) {
        haptic.performHapticFeedback(if (bad) HapticFeedbackType.Reject else HapticFeedbackType.Confirm)
        message = Message(text.replaceFirstChar(Char::uppercase), bad)
    }

    fun run(after: () -> Unit = {}, work: suspend () -> Unit) {
        scope.launch {
            try { work() } catch (e: CancellationException) { throw e } catch (e: Exception) { say(e.message ?: "No se ha podido completar", true) }
            after()
        }
    }

    fun clear(m: Message) { if (message === m) message = null }
}

@Composable
fun rememberAct(): Act {
    val scope = rememberCoroutineScope()
    val haptic = LocalHapticFeedback.current
    return remember { Act(scope, haptic) }
}

@Composable
fun Toast(act: Act, modifier: Modifier = Modifier) {
    val m = act.message
    var last by remember { mutableStateOf(m) }
    if (m != null) last = m
    LaunchedEffect(m) { if (m != null) { delay(if (m.bad) 4800 else 2800); act.clear(m) } }
    AnimatedVisibility(m != null, modifier, slideInVertically { it } + fadeIn(), slideOutVertically { it } + fadeOut()) {
        Row(
            Modifier.padding(horizontal = 20.dp, vertical = 14.dp).background(C.ink, CircleShape).padding(start = 16.dp, end = 20.dp, top = 13.dp, bottom = 13.dp)
                .semantics { liveRegion = LiveRegionMode.Polite },
            Arrangement.spacedBy(10.dp), Alignment.CenterVertically,
        ) {
            Icon(if (last?.bad == true) R.drawable.ic_warning_circle else R.drawable.ic_check, 17.dp, C.bg)
            Line(last?.text.orEmpty(), Type.strong, C.bg, lines = 3)
        }
    }
}
