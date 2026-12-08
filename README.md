# Firmware do amuleto (T-Watch S3)

Este README guarda os fatos de hardware que o código usa e explica, do zero, o que fazer com eles.

## Pinos da tela

Fonte oficial (T-Watch S3, **não** a versão Plus):
<https://github.com/Xinyuan-LilyGO/LilyGoLib/blob/master/variants/lilygo_twatch_s3/pins_arduino.h>

| Nome | GPIO | Para que serve |
| --- | --- | --- |
| MOSI | 13 | Por aqui os dados saem do chip e vão para a tela |
| SCLK | 18 | O "relógio": marca o ritmo em que cada bit é lido |
| CS | 12 | "Chip Select": avisa à tela "o que vem agora é para você" |
| DC | 38 | Diz se o byte atual é um **comando** ou um **pixel** |
| Backlight | 45 | Luz de fundo da tela |
| Reset | — | **Não existe** nesta placa (no arquivo oficial vale `-1`) |
| MISO | — | **Não existe** (a tela só recebe, nunca devolve dados) |

Tela: 240×240 pixels, controlador ST7789, cor RGB565 (16 bits por pixel).

## O que é um "GPIO" (a base de tudo)

O chip ESP32-S3 tem dezenas de pinos metálicos. Cada um é identificado por um número, o **GPIO**.
Um GPIO não faz nada sozinho: você precisa decidir o que ele será.

- **Saída digital**: você manda `alto` (liga, 3,3 V) ou `baixo` (desliga, 0 V).
- **Entrada digital**: você lê se está alto ou baixo.
- **Parte de um barramento**: vários pinos trabalham juntos (é o caso do SPI).

Na prática, "usar o pino 45" quer dizer: dizer ao código "o GPIO 45 é uma saída; agora ponha-o em alto".
Os números da tabela acima são exatamente isso: **o endereço de cada fio que liga o chip à tela**.

## O que é SPI

É um jeito de dois chips conversarem por poucos fios. Neste projeto, o ESP32 manda e a tela escuta.

``` js
  ESP32-S3                      Tela (ST7789)
  GPIO 13 (MOSI) ──── dados ───▶
  GPIO 18 (SCLK) ──── ritmo ───▶
  GPIO 12 (CS)   ──── "é você" ▶
  GPIO 38 (DC)   ──── comando ou pixel? ▶
  GPIO 45        ──── luz de fundo ─────▶ (LED da tela)
```

O DC existe porque a tela recebe dois tipos de coisa pelo mesmo fio de dados:
comandos ("ligue", "vire a orientação") e pixels (as cores). Sem o DC ela não saberia diferenciar.

## O que você faz com esses números (em ordem)

Você vai passar esses números para o código, em três etapas. Faça uma por vez e rode `cargo build` entre elas.

1. **Pegar os pinos.** No `esp-idf-hal` há um objeto (`Peripherals`) que entrega todos os pinos e
   periféricos do chip. Você o pega uma única vez e dele tira o GPIO 13, 18, 12, 38 e 45.
   Pergunta: por que só pode pegar uma vez?
2. **Dar um papel a cada um.**
   - DC e backlight viram **saídas digitais** (pergunta: o que o `esp-idf-hal` pede para criar uma?).
   - MOSI, SCLK e CS entram na criação do **dispositivo SPI** (escolha qual dos SPIs do chip usar).
3. **Entregar ao `mipidsi`.** O SPI e o DC vão para a interface do `mipidsi` (junto com um buffer),
   que vira o driver da tela. O backlight **não** vai para o `mipidsi`: você liga na mão.

Depois disso o `Display` pronto é o que você passa para `Ui::sun(&mut display)`.

## Cuidados

- Sem reset: **não** chame `reset_pin(...)` no `Builder`.
- O `mipidsi` **não** liga o backlight. Se a tela estiver preta, teste ligar o GPIO 45 primeiro.
- Se a tela continuar preta mesmo com o backlight em alto, suspeite do chip de energia (PMU),
  que alimenta a tela em algumas placas. Isso é assunto da Seção 5.
- Se as cores saírem trocadas ou invertidas, use o `TestImage` do `mipidsi` e ajuste
  `invert_colors` / `color_order`.
- Versões: `mipidsi 0.10` usa `embedded-hal 1.0`. Confirme que o `esp-idf-hal` que você usa também usa.

## O chip de energia (PMU AXP2101): hipótese ainda não testada

Teste de 2026-12-08: o backlight (GPIO 45 em alto) **acendeu sem nenhuma configuração do PMU**,
desde que o `main` não termine. Quando o `main` terminava, os `PinDriver` eram destruídos,
o GPIO 45 voltava ao estado padrão e a luz apagava. (Isso corrige uma hipótese anterior,
que culpava o PMU.)

O que **ainda não foi testado**: se o controlador da tela recebe energia sem o PMU.
Segundo o código oficial ([`src/LilyGoWatchS3.cpp`](https://github.com/Xinyuan-LilyGO/LilyGoLib/blob/master/src/LilyGoWatchS3.cpp)):

| Canal do PMU | Alimenta |
| --- | --- |
| ALDO2 (3,3 V) | Backlight da tela (já funcionou sem configurar) |
| ALDO3 (3,3 V) | Tela e toque (**não testado**) |

Se o SPI estiver certo e uma cor sólida não aparecer, o primeiro suspeito é o ALDO3.
Nesse caso é preciso ligar o canal pelo I2C (SDA = GPIO 10, SCL = GPIO 11). O mesmo barramento
atende o RTC, o acelerômetro e o driver do motor de vibração.

## Lições do teste

- Um firmware não pode terminar o `main`: os pinos são soltos quando os drivers saem de escopo.
- `Ctrl+C` no `cargo run` fecha só o monitor; o chip continua rodando. Use `Ctrl+R` ou tire a energia.
