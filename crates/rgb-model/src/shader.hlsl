// O computador em 3D. A luz já vem assada em cada ponto do modelo (tools/computador/assar.py): o ambiente e o quanto cada peça
// acesa chega ali. Aqui ela ganha a cor de agora, e entram os furos, os reflexos e o brilho.

#define PARTS 64
#define MATS 256
#define LAMPS 18
#define LEDS 64

cbuffer Frame : register(b0) {
    row_major float4x4 view;    // do mundo para a tela
    float3 eye;
    float samples;
    float3 back;                // o fundo, já na escala da cena
    float glow;                 // força da luz das peças
    float4 shine[23];           // a cor de cada canal, já com a escala do arquivo; 0: ambiente, 21: luz de baixo do piso, 22: cada componente sozinho
};

cbuffer Parts : register(b1) {
    float4 place[PARTS * 3];    // as três linhas da posição de cada peça
    float4 mood[PARTS];         // x: visível, y: clareza, z: marcada, w: volta do rotor ou qual dos pentes
};

cbuffer Mats : register(b2) {
    float4 base[MATS];          // cor, rugosidade
    float4 kind[MATS];          // metal, força da luz, vidro, verniz
    int4 role[MATS];            // padrão, luminária (-1: não acende), é anel, -
};

cbuffer Leds : register(b3) {
    float4 leds[LAMPS * LEDS];
    float4 mean[LAMPS];
};

cbuffer Step : register(b4) {
    float2 texel;               // um ponto da imagem de entrada
    float first;                // o primeiro passo do clarão
    float unused;
};

struct Corner {
    int4 at : POSITION;
    uint4 id : IDS;             // material, peça, t
    float4 normal : NORMAL;
    int2 uv : UV;
    float4 a : L0; float4 b : L1; float4 c : L2; float4 d : L3; float4 e : L4; float4 f : L5;
};

struct Point {
    float4 screen : SV_Position;
    // Medidos sempre dentro do triângulo: na borda, fora dele, a conta daria pontos brancos.
    centroid float3 world : W;
    centroid float3 normal : N;
    centroid float2 uv : U;
    centroid float4 light : C;  // a luz das peças; w: o ambiente
    centroid float3 turn : T;   // volta em x e y, e a posição reta em z
    nointerpolation uint2 id : I;
};

Point solid_vs(Corner v) {
    uint part = v.id.y;
    float4 p = float4(v.at.xyz * 0.02, 1);
    float3 r0 = place[part * 3].xyz, r1 = place[part * 3 + 1].xyz, r2 = place[part * 3 + 2].xyz;
    Point o;
    o.world = float3(dot(place[part * 3], p), dot(place[part * 3 + 1], p), dot(place[part * 3 + 2], p));
    o.normal = float3(dot(r0, v.normal.xyz), dot(r1, v.normal.xyz), dot(r2, v.normal.xyz));
    o.screen = mul(view, float4(o.world, 1));
    o.uv = v.uv * 0.05;
    float w[24] = { v.a.x, v.a.y, v.a.z, v.a.w, v.b.x, v.b.y, v.b.z, v.b.w, v.c.x, v.c.y, v.c.z, v.c.w,
                    v.d.x, v.d.y, v.d.z, v.d.w, v.e.x, v.e.y, v.e.z, v.e.w, v.f.x, v.f.y, v.f.z, v.f.w };
    float3 sum = 0;
    [unroll] for (int i = 1; i < 21; i++) sum += shine[i].rgb * (w[i] * w[i]);
    o.light = float4(sum, w[0] * w[0] * shine[0].x + w[21] * w[21] * shine[21].x + w[22] * w[22] * shine[22].x);
    float t = v.id.z / 255.0, turn = (t - mood[part].w) * 6.2831853;
    o.turn = float3(sin(turn), cos(turn), t);
    o.id = v.id.xy;
    return o;
}

// ---- os padrões desenhados por conta: furos, telas, aletas e a malha dos tubos ----

float cut(float d, float w) { return saturate(0.5 - d / max(w, 1e-4)); }

// Quanto sobra de chapa num furo redondo ou sextavado, em fileiras desencontradas.
float holes(float2 p, float pitch, float radius, bool hexagon, float open) {
    float2 s = float2(pitch, pitch * 0.8660254);
    float2 q = p / s;
    float row = floor(q.y + 0.5);
    float2 c = float2(q.x + (frac(row * 0.5) > 0.25 ? 0.5 : 0), q.y);
    c = (c - floor(c + 0.5)) * s;
    // O vizinho da fileira de cima ou de baixo pode estar mais perto.
    float2 c2 = c - float2(c.x > 0 ? s.x * 0.5 : -s.x * 0.5, c.y > 0 ? s.y : -s.y);
    if (dot(c2, c2) < dot(c, c)) c = c2;
    float d;
    if (hexagon) { float2 a = abs(c); d = max(a.x * 0.8660254 + a.y * 0.5, a.y) - radius; if (a.x * 0.8660254 + a.y * 0.5 > a.y) d = a.x * 0.8660254 + a.y * 0.5 - radius; }
    else d = length(c) - radius;
    float w = max(length(ddx(p)), length(ddy(p)));
    float sharp = 1 - cut(d, w);
    return lerp(sharp, 1 - open, smoothstep(pitch * 0.28, pitch * 0.8, w));
}

float stripes(float x, float pitch, float fill) {
    float w = fwidth(x), q = abs(frac(x / pitch) - 0.5) * pitch;
    return lerp(cut(q - pitch * fill * 0.5, w), fill, smoothstep(pitch * 0.35, pitch * 0.9, w));
}

float hash(float2 p) { p = frac(p * float2(0.1031, 0.1030)); p += dot(p, p.yx + 33.33); return frac((p.x + p.y) * p.x); }

// ---- o estúdio em volta: três luzes macias, teto claro e chão escuro ----

float softbox(float3 d, float3 to, float wide, float rough) {
    float k = saturate(dot(d, normalize(to)));
    float s = wide + rough * rough * 1.1;
    float a = acos(min(k, 0.99999));
    return exp(-pow(a / s, 4 - 2 * rough)) * (wide * wide) / (s * s);
}

float3 studio(float3 d, float rough) {
    float up = d.z * 0.5 + 0.5;
    float3 sky = lerp(float3(0.030, 0.031, 0.034), float3(0.150, 0.155, 0.165), up * up);
    float3 key = float3(1.0, 0.98, 0.95) * softbox(d, float3(-0.55, -1.15, 1.25), 0.42, rough) * 3.2;
    float3 rim = float3(0.86, 0.93, 1.0) * softbox(d, float3(1.35, 0.35, 0.75), 0.26, rough) * 2.2;
    float3 far = float3(0.92, 0.95, 1.0) * softbox(d, float3(-0.3, 1.3, 0.8), 0.30, rough) * 1.8;
    float3 low = softbox(d, float3(0.15, -0.30, -1.2), 0.42, rough) * 2.4 * shine[21].y * saturate(rough * 3);
    return sky + key + rim + far + low;
}

float3 led(int lamp, float3 turn, bool ring) {
    float at = (ring ? frac(atan2(turn.x, turn.y) / 6.2831853 + 1) : turn.z) * LEDS - 0.5;
    float low = floor(at);
    int a = int(low), b = a + 1;
    if (ring) { a &= LEDS - 1; b &= LEDS - 1; }
    else { a = clamp(a, 0, LEDS - 1); b = clamp(b, 0, LEDS - 1); }
    return lerp(leds[lamp * LEDS + a].rgb, leds[lamp * LEDS + b].rgb, at - low);
}

float4 shade(Point i, out float cover) {
    uint m = i.id.x;
    float3 color = base[m].rgb, v = normalize(eye - i.world), n = i.normal / max(length(i.normal), 1e-4);
    float rough = base[m].w, metal = kind[m].x, force = kind[m].y, coat = kind[m].w;
    int pattern = role[m].x, lamp = role[m].y;
    if (lamp == 12) lamp += int(mood[i.id.y].w + 0.5);
    if (dot(n, v) < 0) n = -n;
    cover = 1;
    float shadow = 1;
    if (pattern == 1) cover = holes(i.uv, 6.6, 2.75, true, 0.62);
    else if (pattern == 2) cover = holes(i.uv, 1.75, 0.58, false, 0.40);
    else if (pattern == 8) cover = holes(i.uv, 3.4, 1.15, false, 0.42);
    else if (pattern == 3) { float s = stripes(i.uv.x, 2.1, 0.42); shadow = lerp(0.10, 1.25, s); rough = 0.30; }
    else if (pattern == 6) {
        float2 p = i.uv; float zig = abs(frac(p.y / 6.0) - 0.5) * 3.2;
        shadow = lerp(0.12, 1.5, stripes(p.x + zig, 1.9, 0.45));
    } else if (pattern == 4) {
        // A trança dos tubos: cada feixe de fios passa por cima de dois e por baixo de dois, o que desenha um V ao longo do tubo.
        float2 g = float2(i.uv.x * 0.62 + i.uv.y, i.uv.x * 0.62 - i.uv.y) / 1.95;
        float2 c = floor(g), f = g - c - 0.5;
        bool over = frac((c.x + c.y) * 0.25) < 0.49;
        float across = over ? f.x : f.y, along = over ? f.y : f.x;
        float w = max(length(ddx(g)), length(ddy(g)));
        float strand = pow(saturate(cos(across * 3.1416)), 0.75) * (0.72 + 0.28 * cos(along * 3.1416)) * (over ? 1.18 : 0.86);
        // Os fios finos de dentro do feixe, só de perto.
        strand *= 1 - 0.22 * (0.5 + 0.5 * cos(across * 25.13)) * saturate(1 - w * 7);
        shadow = lerp(0.22 + 1.15 * strand, 0.82, smoothstep(0.30, 0.85, w));
        color *= shadow; rough = 0.36;
    } else if (pattern == 5) {
        float w = fwidth(i.uv.y);
        shadow = 1 + (hash(float2(floor(i.uv.y * 4), 3)) - 0.5) * 0.35 * saturate(0.6 - w);
    } else if (pattern == 7) {
        // Furos em triângulo, alternando para cima e para baixo.
        float2 p = i.uv / float2(3.6, 5.4); float2 c = floor(p); float2 f = frac(p);
        if (frac((c.x + c.y) * 0.5) > 0.25) f.y = 1 - f.y;
        float w = max(length(ddx(p)), length(ddy(p)));
        float d = max(abs(f.x - 0.5) * 1.7 + (f.y - 0.80), 0.20 - f.y);
        shadow = lerp(1 - cut(d, w) * 0.93, 0.62, smoothstep(0.35, 0.9, w));
    } else if (pattern == 10) {
        // Os furos dos pinos do soquete: um por milímetro. De longe viram um cinza só, sem chuvisco.
        float2 p = i.uv, q = abs(p - floor(p + 0.5));
        float w = max(length(ddx(p)), length(ddy(p)));
        float d = max(max(q.x, q.y) - 0.32, (q.x + q.y) * 0.7071 - 0.36);
        shadow = lerp(1 - cut(d, w) * 0.94, 0.62, smoothstep(0.35, 0.9, w));
    } else if (pattern == 13) {
        // Alumínio escovado: riscos finos ao longo de u, cada um inclinado de um jeito. É o que quebra o reflexo em fios de luz. De longe eles
        // se juntam, e sobra só o brilho mais largo.
        float3 px = ddx(i.world), py = ddy(i.world);
        float2 ux = ddx(i.uv), uy = ddy(i.uv);
        float3 across = (py * ux.x - px * uy.x) * (ux.x * uy.y - ux.y * uy.x < 0 ? -1 : 1);
        across /= max(length(across), 1e-6);
        float w = max(abs(ux.y), abs(uy.y));
        float thick = hash(float2(floor(i.uv.y * 7) + 11, floor(i.uv.x * 0.09 + hash(float2(floor(i.uv.y * 7), 5)) * 7))) - 0.5;
        float thin = hash(float2(floor(i.uv.y * 19) + 37, floor(i.uv.x * 0.16 + hash(float2(floor(i.uv.y * 19), 3)) * 9))) - 0.5;
        thick *= saturate(1.5 - w * 7); thin *= saturate(1.5 - w * 19);
        n = normalize(n + across * (thick * 0.10 + thin * 0.18));
        shadow = 1 + thick * 0.14 + thin * 0.20;
    } else if (pattern == 14) {
        // Grão fino de metal jateado ou de encapsulado de chip.
        float w = max(length(ddx(i.uv)), length(ddy(i.uv)));
        float2 cell = floor(i.uv * 6.5);
        float2 grain = float2(hash(cell + 3), hash(cell.yx + 71)) - 0.5;
        float near_ = saturate(1.4 - w * 6);
        shadow = 1 + (grain.x + grain.y) * 0.34 * near_;
        rough += grain.x * 0.12 * near_;
    } else if (pattern == 11) {
        // As aletas da placa de vídeo: a borda clara de cada chapa e, no vão, o lado da vizinha, que escurece quanto mais fundo o olho entra.
        const float pitch = 1.83, edge = 0.36, gap = pitch - edge, fade = 2.4;
        float3 px = ddx(i.world), py = ddy(i.world);
        float2 ux = ddx(i.uv), uy = ddy(i.uv);
        float turn = ux.x * uy.y - ux.y * uy.x < 0 ? -1 : 1;
        float3 along = (px * uy.y - py * ux.y) * turn, down = (py * ux.x - px * uy.x) * turn;
        along /= max(length(along), 1e-6); down /= max(length(down), 1e-6);
        float side = dot(v, along), slope = max(abs(side) / max(abs(dot(n, v)), 0.05), 0.02);
        float at = clamp(frac(i.uv.x / pitch - 0.5) * pitch - edge * 0.5, 0, gap), deep = (side > 0 ? at : gap - at) / slope;
        float far = smoothstep(pitch * 0.35, pitch * 0.9, fwidth(i.uv.x));
        float flank = lerp(exp(-deep / fade), (1 - exp(-gap / (slope * fade))) * slope * fade / gap, far);
        float inside = 0.03 + 0.30 * flank;
        // O tubo de calor que atravessa as aletas aparece no fundo do vão, só quando se olha quase de frente.
        if (abs(i.uv.y) < 3) {
            float t = i.uv.y / 3;
            float3 curve = normalize(n * sqrt(1 - t * t) + down * t);
            float seen = lerp(smoothstep(4, 9, deep), saturate(1 - slope * 6 / gap), far);
            inside += seen * dot(studio(reflect(-v, curve), 0.22), 0.55) * (1 - t * t);
        }
        shadow = lerp(inside, 1.35, stripes(i.uv.x, pitch, edge / pitch));
    }

    float ndv = saturate(dot(n, v));
    float3 f0 = lerp(0.04, color, metal);
    float3 fresnel = f0 + (max(1 - rough, f0) - f0) * pow(1 - ndv, 5);
    float open = saturate(i.light.w * 2.2);
    float3 r = reflect(-v, n);
    float3 lit = i.light.rgb * glow * 1.9, white = float3(1.35, 1.335, 1.31);
    // Quem acende já tem a cor dada pelo LED: o plástico leitoso quase não devolve a luz de fora.
    float3 matte = color * (1 - metal) * (i.light.w * white + lit) * (lamp >= 0 && lamp != 254 ? 0.12 : 1);
    float3 mirror = fresnel * (studio(r, rough) * open + lit * (metal > 0.5 ? 0.9 : 0.55));
    if (pattern == 12) {
        // Metal preto e polido: três pares de luzes altas e estreitas em volta dão os dois fios claros que um tubo mostra numa sala.
        // Vale o par que está do lado de quem olha; só aparece onde o metal é curvo e se apaga perto da borda do tubo. De longe, o fio
        // se espalha em vez de piscar.
        float2 q = r.xy / max(length(r.xy), 1e-4);
        float2 wide = fwidth(q), side = v.xy / max(length(v.xy), 1e-4);
        float blur = min(length(wide) * 0.5, 0.8), line_ = 0.085, w = sqrt(line_ * line_ + blur * blur);
        float bend = smoothstep(0.03, 0.14, length(fwidth(n)) / max(length(fwidth(i.world)), 1e-5));
        static const float2 lamps[3] = { float2(-0.9659, -0.2588), float2(0.7071, -0.7071), float2(0.2588, 0.9659) };
        float thin = 0, soft = 0;
        [unroll] for (int s = 0; s < 3; s++) {
            float turn = atan2(lamps[s].x * q.y - lamps[s].y * q.x, dot(lamps[s], q)), near_ = smoothstep(0.2, 0.8, dot(lamps[s], side));
            float2 off = (float2(turn - 0.35, turn + 0.35)) / w;
            thin += dot(exp(-off * off), float2(1.0, 0.62)) * line_ / w * near_;
            soft += exp(-(turn + 0.9) * (turn + 0.9) / 0.30) * near_;
        }
        float fade = ndv * ndv * ndv;
        mirror += (thin * 0.66 + soft * 0.035) * force * fade * bend * open * float3(1.0, 0.992, 0.978);
    }
    if (coat > 0) mirror += (0.04 + 0.96 * pow(1 - ndv, 5)) * coat * (studio(r, 0.04) * open + lit * 0.25);
    float3 sum = (matte + mirror) * (pattern == 4 ? 1 : shadow);
    if (lamp >= 0) {
        float3 c = lamp == 254 ? float3(0.12, 0.14, 1.0) : led(lamp, i.turn, role[m].z > 0);
        // As pás são leitosas: a luz vem do miolo, se mistura e mostra a curva delas.
        if (force < 0.6 && lamp != 254) {
            c = lerp(mean[lamp].rgb, c, 0.80);
            c *= force * (0.30 + 0.85 * ndv * ndv) * (0.75 + 0.5 * saturate(n.z * 0.5 + 0.5));
        } else c *= force;
        sum += c * glow;
    }
    return float4(sum * mood[i.id.y].y, 1);
}

float dither(float2 p) { return frac(52.9829189 * frac(dot(floor(p), float2(0.06711056, 0.00583715)))); }

struct Pixel { float4 color : SV_Target; uint cover : SV_Coverage; };

Pixel solid_ps(Point i) {
    float cover;
    Pixel o;
    o.color = shade(i, cover);
    if (role[i.id.x].x == 9) {
        // O piso: o fundo da tela com a sombra e a luz que o gabinete derrama, sumindo na borda.
        float far = smoothstep(640, 250, length(i.world.xy));
        float shadow = saturate(i.light.w / 0.62);
        float3 spill = i.light.rgb * glow * 0.060;
        o.color = float4(back * lerp(1, 0.25 + 0.75 * shadow, far) + spill * far, 1);
        cover = saturate((eye.z - i.world.z) / 60);
    }
    cover *= mood[i.id.y].x;
    int all = int(samples), n = int(floor(cover * samples + dither(i.screen.xy)));
    clip(n - 1);
    // Espalha as amostras: as primeiras n de uma ordem embaralhada.
    static const uint order8[8] = { 0, 5, 3, 6, 1, 4, 2, 7 };
    static const uint order4[4] = { 0, 2, 1, 3 };
    uint mask = 0;
    [loop] for (int k = 0; k < min(n, all); k++) mask |= 1u << (all == 8 ? order8[k] : all == 4 ? order4[k] : uint(k));
    o.cover = mask;
    return o;
}

float4 glass_ps(Point i, bool front : SV_IsFrontFace) : SV_Target {
    float3 v = normalize(eye - i.world), n = normalize(i.normal);
    float ndv = dot(n, v);
    clip(ndv);
    float mirror = 0.04 + 0.96 * pow(1 - ndv, 5);
    float seen = mood[i.id.y].x;
    float through = lerp(1, 1 - kind[i.id.x].z, seen) * (1 - mirror * seen);
    // De baixo, o reflexo do estúdio cobriria o que se quer ver lá dentro.
    return float4(studio(reflect(-v, n), 0.05) * mirror * seen * 0.45 * (1 - 0.75 * shine[21].y), through);
}

float4 mask_ps(Point i) : SV_Target {
    int p = role[i.id.x].x;
    clip(p == 1 || p == 2 || p == 8 ? -1 : 1);
    return mood[i.id.y].z;
}

uint name_ps(Point i) : SV_Target {
    int p = role[i.id.x].x;
    clip(p == 1 || p == 2 || p == 8 || p == 9 || mood[i.id.y].x < 0.4 ? -1 : 1);
    return i.id.y + 1;
}

// ---- depois da cena: juntar as amostras, o clarão em volta das luzes e a revelação ----

Texture2DMS<float4> scene_ms : register(t0);
Texture2D<float4> scene : register(t0);
Texture2D<float4> bloom : register(t1);
Texture2D<float4> marks : register(t2);
SamplerState soft_edge : register(s0);

struct Full { float4 screen : SV_Position; float2 uv : U; };

Full screen_vs(uint i : SV_VertexID) {
    Full o;
    o.uv = float2((i << 1) & 2, i & 2);
    o.screen = float4(o.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}

float4 resolve_ps(Full i) : SV_Target {
    float3 sum = 0; float all = 0;
    [loop] for (int s = 0; s < int(samples); s++) {
        // O `max` também joga fora um ponto inválido: no clarão, um só apagaria um pedaço inteiro da imagem.
        float3 c = min(max(scene_ms.Load(int2(i.screen.xy), s).rgb, 0), 500);
        // Sem este peso, uma amostra muito acesa serrilharia a borda.
        float w = 1 / (1 + max(c.r, max(c.g, c.b)));
        sum += c * w; all += w;
    }
    return float4(sum / all, 1);
}

float4 down_ps(Full i) : SV_Target {
    float2 t = texel;
    float3 c = scene.Sample(soft_edge, i.uv).rgb * 0.25;
    c += (scene.Sample(soft_edge, i.uv + t * float2(-1, -1)).rgb + scene.Sample(soft_edge, i.uv + t * float2(1, -1)).rgb
        + scene.Sample(soft_edge, i.uv + t * float2(-1, 1)).rgb + scene.Sample(soft_edge, i.uv + t * float2(1, 1)).rgb) * 0.125;
    c += (scene.Sample(soft_edge, i.uv + t * float2(-2, 0)).rgb + scene.Sample(soft_edge, i.uv + t * float2(2, 0)).rgb
        + scene.Sample(soft_edge, i.uv + t * float2(0, -2)).rgb + scene.Sample(soft_edge, i.uv + t * float2(0, 2)).rgb) * 0.0625;
    // Só o que passa do claro normal vira clarão, e só no primeiro passo.
    if (first > 0) { float top = max(c.r, max(c.g, c.b)); c *= smoothstep(0.25, 1.6, top); }
    return float4(c, 1);
}

float4 up_ps(Full i) : SV_Target {
    float2 t = texel;
    float3 c = scene.Sample(soft_edge, i.uv).rgb * 0.25;
    c += (scene.Sample(soft_edge, i.uv + t * float2(-1, 0)).rgb + scene.Sample(soft_edge, i.uv + t * float2(1, 0)).rgb
        + scene.Sample(soft_edge, i.uv + t * float2(0, -1)).rgb + scene.Sample(soft_edge, i.uv + t * float2(0, 1)).rgb) * 0.125;
    c += (scene.Sample(soft_edge, i.uv + t * float2(-1, -1)).rgb + scene.Sample(soft_edge, i.uv + t * float2(1, -1)).rgb
        + scene.Sample(soft_edge, i.uv + t * float2(-1, 1)).rgb + scene.Sample(soft_edge, i.uv + t * float2(1, 1)).rgb) * 0.0625;
    return float4(c, 1);
}

float3 srgb(float3 c) { return c < 0.0031308 ? c * 12.92 : 1.055 * pow(abs(c), 1 / 2.4) - 0.055; }

float4 final_ps(Full i) : SV_Target {
    float3 c = scene.Load(int3(i.screen.xy, 0)).rgb + bloom.Sample(soft_edge, i.uv).rgb * 0.085;
    c = srgb(1 - exp(-1.25 * c));
    float here = marks.Load(int3(i.screen.xy, 0)).r, edge = 0, soft = 0;
    [unroll] for (int k = 0; k < 16; k++) {
        float2 d; sincos(k * 0.39269908, d.x, d.y);
        edge = max(edge, marks.SampleLevel(soft_edge, i.uv + d * texel * 1.0, 0).r);
        soft += marks.SampleLevel(soft_edge, i.uv + d * texel * 3.0, 0).r / 16;
    }
    float3 orange = float3(1.0, 0.424, 0.20);
    c = lerp(c, orange, saturate(edge - here) * 0.95);
    c = lerp(c, orange, saturate(soft - here) * 0.28);
    // Um pontinho de ruído: sem ele o fundo liso formaria faixas.
    c += (dither(i.screen.xy) - 0.5) / 255;
    return float4(c, 1);
}
