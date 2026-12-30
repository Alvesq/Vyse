package com.simohypers.limusic.account

import androidx.compose.animation.*
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import com.simohypers.limusic.domain.data.model.browse.album.Track
import kotlinx.coroutines.launch

@Composable
internal fun ProfileDialog(onClose: () -> Unit, play: (Track) -> Unit) {
    val profile by VyseAccounts.profile.collectAsState()
    val scope = rememberCoroutineScope()
    var user by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    var text by remember { mutableStateOf("") }
    var error by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var chat by remember(profile.name) { mutableStateOf(false) }
    fun runAction(action: suspend ProfileStore.() -> Unit) {
        if (busy) return
        busy = true
        error = ""
        scope.launch {
            try { VyseAccounts.store.action() }
            catch (e: IllegalArgumentException) { error = "Confira o usuário e a senha. Ao criar um perfil, escolha um nome livre." }
            catch (e: Exception) { error = "Não foi possível salvar neste aparelho." }
            finally { busy = false; password = "" }
        }
    }
    val shape = RoundedCornerShape(15.dp)
    Dialog(onDismissRequest = { if (!busy) onClose() }) {
        Surface(shape = RoundedCornerShape(28.dp), color = MaterialTheme.colorScheme.surfaceContainerHigh) {
            LazyColumn(Modifier.fillMaxWidth().imePadding().padding(20.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                item {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text("Conta Vyse",style = MaterialTheme.typography.titleLarge)
                        TextButton(onClick = onClose, enabled = !busy) { Text("Fechar") }
                    }
                    if (busy) LinearProgressIndicator(Modifier.fillMaxWidth())
                    if (error.isNotEmpty()) Text(error,color = MaterialTheme.colorScheme.error)
                }
                if (profile.name.isBlank()) {
                    item {
                        Text("Perfil local deste aparelho. Use de 3 a 28 letras, números, _ ou - e uma senha de 10 a 256 caracteres.")
                    }
                    item { OutlinedTextField(user,{user = it.take(28)},singleLine=true,label={Text("Usuário")},shape=shape) }
                    item { OutlinedTextField(password,{password = it.take(256)},singleLine=true,label={Text("Senha")},
                        visualTransformation=PasswordVisualTransformation(),shape=shape) }
                    item {
                        Button(onClick={runAction { authenticate(user,password,false) }},enabled=!busy,shape=shape,modifier=Modifier.fillMaxWidth()) { Text("Entrar") }
                        OutlinedButton(onClick={runAction { authenticate(user,password,true) }},enabled=!busy,shape=shape,modifier=Modifier.fillMaxWidth()) { Text("Criar conta") }
                    }
                } else {
                    item {
                        Text("@"+profile.name,style=MaterialTheme.typography.titleMedium)
                        Text("Curtidas privadas e chat compartilhado entre os perfis deste aparelho.")
                        Row(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
                            FilterChip(selected=!chat,onClick={chat=false},label={Text("Curtidas · "+profile.likes.size)})
                            FilterChip(selected=chat,onClick={chat=true},label={Text("Chat local")})
                        }
                        TextButton(onClick={runAction { logout(); text="" }}, enabled=!busy) { Text("Sair da conta") }
                    }
                    if (chat) {
                        item {
                            OutlinedTextField(text,{text=it.take(500)},shape=shape,label={Text("Mensagem")},maxLines=4)
                            Button(onClick={runAction { send(text); text="" }},enabled=text.isNotBlank() && !busy,shape=shape){ Text("Enviar") }
                            if (profile.chat.isEmpty()) Text("Nenhuma mensagem ainda.")
                        }
                        items(profile.chat) { (author,body) ->
                            Column(Modifier.animateItem()) {
                                Text("@"+author,color=MaterialTheme.colorScheme.primary)
                                Text(body)
                            }
                        }
                    } else {
                        if (profile.likes.isEmpty()) item { Text("Toque no coração do player para salvar uma música.") }
                        items(profile.likes.values.toList(),key={it.videoId}) { track ->
                            Row(Modifier.fillMaxWidth().animateItem()) {
                                Text(track.title,Modifier.weight(1f).clickable { play(track); onClose() }.padding(vertical=12.dp))
                                TextButton(onClick={runAction { like(track) }},enabled=!busy){ Text("Remover") }
                            }
                        }
                    }
                }
            }
        }
    }
}
