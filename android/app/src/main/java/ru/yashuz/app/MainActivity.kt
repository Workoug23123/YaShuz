package ru.yashuz.app

import android.content.Context
import android.content.Intent
import android.media.AudioManager
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        var initError: String? = null
        try {
            val audioManager = getSystemService(Context.AUDIO_SERVICE) as? AudioManager
            val sampleRate = audioManager
                ?.getProperty(AudioManager.PROPERTY_OUTPUT_SAMPLE_RATE)
                ?.toIntOrNull()
                ?: 48000

            YaShuzNative.init(
                applicationContext,
                filesDir.absolutePath,
                cacheDir.absolutePath,
                sampleRate,
            )
        } catch (t: Throwable) {
            initError = "${t::class.java.simpleName}: ${t.message ?: "unknown error"}"
        }

        setContent {
            MaterialTheme(
                colorScheme = darkColorScheme(
                    background = Color(0xFF000000),
                    surface = Color(0xFF0E0E10),
                    primary = Color(0xFFFFDE00),
                    onPrimary = Color(0xFF111116),
                    onBackground = Color(0xFFF2F2F5),
                )
            ) {
                Surface(modifier = Modifier.fillMaxSize()) {
                    if (initError != null) {
                        YaShuzErrorScreen(initError)
                    } else {
                        YaShuzRootScreen()
                    }
                }
            }
        }
    }
}

private fun formatTime(sec: Float): String {
    val total = sec.toInt().coerceAtLeast(0)
    val m = total / 60
    val s = total % 60
    return "%d:%02d".format(m, s)
}

@Composable
private fun YaShuzErrorScreen(message: String) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .padding(24.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = "YaShuz — ошибка запуска",
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.primary,
        )
        Spacer(modifier = Modifier.height(12.dp))
        Text(
            text = message,
            style = MaterialTheme.typography.bodyMedium,
            color = Color(0xFFF2F2F5),
        )
    }
}

@Composable
private fun YaShuzRootScreen() {
    var loggedIn by remember {
        mutableStateOf(runCatching { YaShuzNative.isLoggedIn() }.getOrDefault(false))
    }
    if (!loggedIn) {
        YaShuzLoginScreen(onLoggedIn = { loggedIn = true })
    } else {
        YaShuzPlayerScreen()
    }
}

@Composable
private fun YaShuzLoginScreen(onLoggedIn: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var userCode by remember { mutableStateOf("") }
    var statusText by remember { mutableStateOf("Нажмите «Войти через Яндекс ID»") }
    var busy by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .padding(28.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = "YaShuz",
            style = MaterialTheme.typography.headlineLarge,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.primary,
        )
        Spacer(modifier = Modifier.height(10.dp))
        Text(
            text = statusText,
            style = MaterialTheme.typography.bodyMedium,
            color = Color(0xFF9898A3),
        )
        if (userCode.isNotEmpty()) {
            Spacer(modifier = Modifier.height(20.dp))
            Text(
                text = userCode,
                fontSize = 32.sp,
                fontWeight = FontWeight.Bold,
                letterSpacing = 4.sp,
                color = MaterialTheme.colorScheme.onBackground,
            )
            Spacer(modifier = Modifier.height(12.dp))
            OutlinedButton(onClick = {
                val intent = Intent(Intent.ACTION_VIEW, Uri.parse("https://ya.ru/device"))
                context.startActivity(intent)
            }) {
                Text("Открыть ya.ru/device")
            }
        }
        Spacer(modifier = Modifier.height(28.dp))
        Button(
            enabled = !busy,
            colors = ButtonDefaults.buttonColors(
                containerColor = MaterialTheme.colorScheme.primary,
                contentColor = MaterialTheme.colorScheme.onPrimary,
            ),
            onClick = {
                busy = true
                statusText = "Запрашиваем код устройства…"
                scope.launch {
                    val startResp = withContext(Dispatchers.IO) { JSONObject(YaShuzNative.startDeviceLogin()) }
                    if (!startResp.optBoolean("ok", false)) {
                        statusText = "Ошибка: ${startResp.optString("error")}"
                        busy = false
                        return@launch
                    }
                    val deviceCode = startResp.getString("device_code")
                    userCode = startResp.getString("user_code")
                    val intervalMs = (startResp.optLong("interval", 5L).coerceAtLeast(3L)) * 1000L
                    statusText = "Введите код на ya.ru/device"

                    while (true) {
                        delay(intervalMs)
                        val poll = withContext(Dispatchers.IO) {
                            JSONObject(YaShuzNative.pollDeviceLogin(deviceCode))
                        }
                        when (poll.optString("status")) {
                            "ok" -> {
                                onLoggedIn()
                                return@launch
                            }
                            "failed" -> {
                                statusText = "Вход отклонён: ${poll.optString("error")}"
                                busy = false
                                return@launch
                            }
                        }
                    }
                }
            },
        ) {
            Text(if (busy) "Ожидание входа…" else "Войти через Яндекс ID")
        }
    }
}

@Composable
private fun YaShuzPlayerScreen() {
    var title by remember { mutableStateOf("YaShuz") }
    var artists by remember { mutableStateOf("Нажмите «Моя волна» для старта") }
    var playing by remember { mutableStateOf(false) }
    var position by remember { mutableFloatStateOf(0f) }
    var duration by remember { mutableFloatStateOf(0f) }
    var dragging by remember { mutableStateOf(false) }
    var dragPos by remember { mutableFloatStateOf(0f) }

    LaunchedEffect(Unit) {
        while (true) {
            runCatching {
                val obj = JSONObject(YaShuzNative.statusJson())
                val t = obj.optString("title")
                if (t.isNotEmpty()) {
                    title = t
                    artists = obj.optString("artists")
                }
                playing = obj.optBoolean("playing", false)
                if (!dragging) {
                    position = obj.optDouble("position", 0.0).toFloat()
                }
                duration = obj.optDouble("duration", 0.0).toFloat()
            }
            delay(350)
        }
    }

    val shownPos = if (dragging) dragPos else position

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .padding(24.dp),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = title,
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            color = MaterialTheme.colorScheme.onBackground,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Spacer(modifier = Modifier.height(6.dp))
        Text(
            text = artists,
            style = MaterialTheme.typography.bodyMedium,
            color = Color(0xFF9898A3),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Spacer(modifier = Modifier.height(24.dp))
        Slider(
            value = if (duration > 0f) (shownPos / duration).coerceIn(0f, 1f) else 0f,
            onValueChange = { frac ->
                dragging = true
                dragPos = frac * duration
            },
            onValueChangeFinished = {
                YaShuzNative.seek(dragPos)
                dragging = false
            },
            colors = SliderDefaults.colors(
                thumbColor = MaterialTheme.colorScheme.primary,
                activeTrackColor = MaterialTheme.colorScheme.primary,
            ),
            modifier = Modifier.fillMaxWidth(),
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(formatTime(shownPos), color = Color(0xFF9898A3), fontSize = 12.sp)
            Text(formatTime(duration), color = Color(0xFF9898A3), fontSize = 12.sp)
        }
        Spacer(modifier = Modifier.height(24.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
        ) {
            OutlinedButton(onClick = { YaShuzNative.prev() }) { Text("Назад") }
            Button(
                onClick = { YaShuzNative.togglePlay() },
                colors = ButtonDefaults.buttonColors(
                    containerColor = MaterialTheme.colorScheme.primary,
                    contentColor = MaterialTheme.colorScheme.onPrimary,
                ),
            ) {
                Text(if (playing) "Пауза" else "Играть")
            }
            OutlinedButton(onClick = { YaShuzNative.next() }) { Text("Далее") }
        }
        Spacer(modifier = Modifier.height(20.dp))
        OutlinedButton(onClick = { YaShuzNative.playWave() }) {
            Text("Моя волна")
        }
    }
}
