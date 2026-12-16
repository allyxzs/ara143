//! JSON mínimo (só o que o ARA 143 precisa): escapar strings para
//! saída e extrair "premissas" (array de strings) e "conclusao"
//! (string) da entrada, sem crates externas.

pub fn escapar(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len() + 2);
    for c in texto.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s
}

pub fn aspas(texto: &str) -> String {
    format!("\"{}\"", escapar(texto))
}

/// Lê uma string JSON a partir de `inicio` (posição da aspa inicial).
/// Devolve o conteúdo e a posição logo após a aspa final.
fn ler_string(bytes: &[char], inicio: usize) -> Option<(String, usize)> {
    if bytes.get(inicio) != Some(&'"') {
        return None;
    }
    let mut saida = String::new();
    let mut i = inicio + 1;
    while i < bytes.len() {
        match bytes[i] {
            '"' => return Some((saida, i + 1)),
            '\\' => {
                i += 1;
                match bytes.get(i) {
                    Some('n') => saida.push('\n'),
                    Some('t') => saida.push('\t'),
                    Some('r') => saida.push('\r'),
                    Some('u') => {
                        let hex: String = bytes.get(i + 1..i + 5)?.iter().collect();
                        let codigo = u32::from_str_radix(&hex, 16).ok()?;
                        saida.push(char::from_u32(codigo).unwrap_or('?'));
                        i += 4;
                    }
                    Some(&c) => saida.push(c),
                    None => return None,
                }
                i += 1;
            }
            c => {
                saida.push(c);
                i += 1;
            }
        }
    }
    None
}

/// Extrai o valor string de uma chave simples: "chave": "valor".
pub fn extrair_string(json: &str, chave: &str) -> Option<String> {
    let chars: Vec<char> = json.chars().collect();
    let alvo = format!("\"{}\"", chave);
    let pos = json.find(&alvo)?;
    let resto = &json[pos + alvo.len()..];
    let dois_pontos = resto.find(':')?;
    let depois = &resto[dois_pontos + 1..];
    let desloc = depois.len() - depois.trim_start().len();
    let inicio_chars = json[..pos + alvo.len() + dois_pontos + 1 + desloc]
        .chars()
        .count();
    ler_string(&chars, inicio_chars).map(|(s, _)| s)
}

/// Extrai um array de strings: "chave": ["a", "b"].
pub fn extrair_array_strings(json: &str, chave: &str) -> Option<Vec<String>> {
    let alvo = format!("\"{}\"", chave);
    let pos = json.find(&alvo)?;
    let resto = &json[pos + alvo.len()..];
    let abre = resto.find('[')?;
    let fecha = resto.find(']')?;
    if fecha < abre {
        return None;
    }
    let dentro = &resto[abre + 1..fecha];
    let chars: Vec<char> = dentro.chars().collect();
    let mut itens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            let (s, proximo) = ler_string(&chars, i)?;
            itens.push(s);
            i = proximo;
        } else {
            i += 1;
        }
    }
    Some(itens)
}

pub fn analisar_entrada(json: &str) -> Result<(Vec<String>, String), String> {
    let premissas = extrair_array_strings(json, "premissas")
        .ok_or("entrada precisa de \"premissas\": [\"...\", \"...\"]")?;
    let conclusao = extrair_string(json, "conclusao")
        .ok_or("entrada precisa de \"conclusao\": \"...\"")?;
    Ok((premissas, conclusao))
}
