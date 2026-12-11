//! Player-facing text, Thai and English (plain Rust).

/// Message prefix of every reply.
pub const P: &str = "&8[&bPerms&8]&r ";

/// (key, Thai, English). `{0}` … `{9}` are filled by `fill`.
const TEXT: &[(&str, &str, &str)] = &[
    ("no_perm", "&cคุณไม่มีสิทธิ์ใช้คำสั่งนี้ &7({0})", "&cVoce nao tem permissao para isso &7({0})"),
    ("usage", "&eวิธีใช้: &f/lp {0}", "&eUso: &f/lp {0}"),
    ("unknown_sub", "&cไม่รู้จักคำสั่งย่อย &f{0} &7· ลอง &f/lp help", "&cSubcomando desconhecido &f{0} &7· tente &f/lp help"),
    ("no_user", "&cไม่พบผู้เล่น &f{0} &7(ต้องเคยเข้าเซิร์ฟเวอร์อย่างน้อยหนึ่งครั้ง)", "&cJogador &f{0} &cnao encontrado &7(precisa ter entrado no servidor pelo menos uma vez)"),
    ("no_group", "&cไม่มีกลุ่ม &f{0}", "&cGrupo &f{0} &cnao existe"),
    ("no_track", "&cไม่มี track &f{0}", "&cTrack &f{0} &cnao existe"),
    ("bad_name", "&cชื่อ &f{0} &cใช้ไม่ได้ &7(a-z 0-9 _ - ไม่เกิน 32 ตัว)", "&cO nome &f{0} &cnao e permitido &7(a-z 0-9 _ -, no maximo 32)"),
    ("bad_node", "&cnode &f{0} &cใช้ไม่ได้ &7(ห้ามเว้นวรรค ห้ามขึ้นต้นด้วย - ไม่เกิน 160 ตัว)", "&cO node &f{0} &cnao e permitido &7(sem espacos, sem - no inicio, no maximo 160)"),
    ("bad_context", "&cบริบท &f{0} &cไม่ถูกต้อง &7(เช่น world=nether gamemode=creative)", "&cContexto invalido &f{0} &7(por exemplo world=nether gamemode=creative)"),
    ("bad_duration", "&cเวลา &f{0} &cไม่ถูกต้อง &7(เช่น 30s 10m 2h 7d 1mo)", "&cDuracao invalida &f{0} &7(por exemplo 30s 10m 2h 7d 1mo)"),
    ("bad_number", "&cตัวเลข &f{0} &cไม่ถูกต้อง", "&cNumero invalido &f{0}"),
    ("bad_bool", "&cต้องเป็น true หรือ false ไม่ใช่ &f{0}", "&cEsperado true ou false, nao &f{0}"),
    ("full", "&cเก็บ node ได้ไม่เกิน {0} รายการต่อหนึ่งกลุ่มหรือผู้เล่น", "&cUm grupo ou jogador guarda no maximo {0} nodes"),
    ("too_many", "&cมีได้ไม่เกิน {0} รายการ ลบของเก่าก่อน", "&cPode haver no maximo {0} destes; remova alguns antes"),
    ("unknown_ctx", "&ePerms ยังไม่รู้จักบริบท &f{0} &eจึงบันทึกไว้เฉย ๆ และ node นี้จะยังไม่มีผล", "&eO contexto &f{0} &efoi salvo, mas o Perms nao o conhece, entao este node nunca vale"),
    // guard
    ("guard_node", "&cคุณให้ &f{0} &cไม่ได้ เพราะคุณเองไม่มีสิทธิ์นี้", "&cVoce nao pode dar &f{0}&c: voce mesmo nao tem"),
    ("guard_undeny", "&cคุณเอาข้อห้าม &f{0} &cออกไม่ได้ เพราะคุณเองไม่มีสิทธิ์นี้", "&cVoce nao pode tirar a negacao de &f{0}&c: voce mesmo nao tem"),
    ("guard_group", "&cกลุ่ม &f{0} &cมีน้ำหนักสูงกว่ากลุ่มหลักของคุณ", "&cO grupo &f{0} &ctem peso maior que o seu grupo principal"),
    ("guard_user", "&cผู้เล่น &f{0} &cอยู่กลุ่มที่สูงกว่าคุณ", "&cO jogador &f{0} &cesta num grupo de peso maior que o seu"),
    ("guard_weight", "&cตั้งน้ำหนักสูงกว่ากลุ่มหลักของคุณไม่ได้ &7({0})", "&cVoce nao pode definir um peso acima do seu grupo principal &7({0})"),
    ("guard_group_node", "&cคุณให้กลุ่ม &f{0} &cไม่ได้ เพราะกลุ่มนี้มี &f{1} &cซึ่งคุณเองไม่มี", "&cVoce nao pode dar o grupo &f{0}&c: ele tem &f{1}&c, que voce nao tem"),
    ("guard_owner", "&cคำสั่งนี้ใช้ได้เฉพาะ console หรือ op ระดับ 4", "&cSo o console ou um operador nivel 4 pode fazer isso"),
    // holders
    ("user_title", "&bผู้เล่น &f{0} &7({1}) {2}", "&bJogador &f{0} &7({1}) {2}"),
    ("online", "&aออนไลน์", "&aonline"),
    ("offline", "&7ออฟไลน์", "&7offline"),
    ("group_title", "&bกลุ่ม &f{0}{1} &7น้ำหนัก &f{2}", "&bGrupo &f{0}{1} &7peso &f{2}"),
    ("line_primary", " &7กลุ่มหลัก: &f{0} &7(น้ำหนัก {1})", " &7Grupo principal: &f{0} &7(peso {1})"),
    ("line_inherits", " &7สืบทอดจาก: &f{0}", " &7Herda de: &f{0}"),
    ("line_prefix", " &7Prefix: &r{0}&7 · Suffix: &r{1}", " &7Prefixo: &r{0}&7 · Sufixo: &r{1}"),
    ("line_context", " &7บริบทตอนนี้: &f{0}", " &7Contexto atual: &f{0}"),
    ("line_counts", " &7node ของตัวเอง: &f{0} &7(สิทธิ์ {1}, กลุ่ม {2}, meta {3})", " &7Nodes proprios: &f{0} &7(permissoes {1}, grupos {2}, meta {3})"),
    ("line_members", " &7สมาชิก: ผู้เล่น &f{0} &7คน, กลุ่มที่สืบทอด &f{1}", " &7Membros: &f{0} &7jogadores, &f{1} &7grupos herdam dele"),
    ("none", "&7(ไม่มี)", "&7(nenhum)"),
    ("implicit", "&7(โดยปริยาย)", "&7(implicito)"),
    ("more", " &7… และอีก {0} รายการ", " &7… e mais {0}"),
    ("perm_title", "&bสิทธิ์ของ &f{0} &7({1} รายการ)", "&bPermissoes de &f{0} &7({1})"),
    ("parent_title", "&bกลุ่มของ &f{0}", "&bGrupos de &f{0}"),
    ("meta_title", "&bMeta ของ &f{0}", "&bMeta de &f{0}"),
    ("set", "&aตั้ง {1} &aให้ &f{0} &aแล้ว", "&aDefinido {1} &apara &f{0}"),
    ("set_same", "&e{0} มี {1} &eอยู่แล้ว", "&e{0} ja tem {1}"),
    ("unset", "&aเอา {1} &aออกจาก &f{0} &aแล้ว", "&aRemovido {1} &ade &f{0}"),
    ("unset_none", "&e{0} ไม่มี &f{1} &eที่ตรงกับบริบทนี้", "&e{0} nao tem &f{1} &enesse contexto"),
    ("cleared", "&aล้าง {1} รายการของ &f{0} &aแล้ว", "&aLimpos {1} nodes de &f{0}"),
    ("check_own", " &7ตั้งไว้เอง: {0}", " &7Definido direto: {0}"),
    ("check_eff", " &7Perms ตอบ: {0} &7จาก &f{1} &7(ตรงกับ &f{2}&7)", " &7Perms diz: {0} &7de &f{1} &7(bateu com &f{2}&7)"),
    ("check_none", " &7Perms ไม่ได้ตั้ง node นี้ไว้ จึงใช้ค่าเริ่มต้นของเซิร์ฟเวอร์ (op และค่าที่ปลั๊กอินลงทะเบียน)", " &7O Perms nao tem nada neste node, entao vale o padrao do servidor (nivel de op e o padrao registrado pelo plugin)"),
    ("check_final", " &7ผลจริงตอนนี้: {0}", " &7Resultado agora: {0}"),
    ("check_title", "&bตรวจ &f{1} &bของ &f{0}", "&bVerificar &f{1} &bpara &f{0}"),
    ("parent_set", "&aตั้งกลุ่มของ &f{0} &aเป็น &f{1} &aแล้ว", "&aGrupo de &f{0} &adefinido como &f{1}"),
    ("parent_add", "&aเพิ่ม &f{0} &aเข้ากลุ่ม &f{1} &aแล้ว{2}", "&aAdicionado &f{0} &aem &f{1}{2}"),
    ("parent_remove", "&aเอา &f{0} &aออกจากกลุ่ม &f{1} &aแล้ว", "&aRemovido &f{0} &ade &f{1}"),
    ("parent_not", "&e{0} ไม่ได้อยู่กลุ่ม &f{1}", "&e{0} nao esta em &f{1}"),
    ("for_time", " &7เป็นเวลา &f{0}", " &7por &f{0}"),
    ("self_parent", "&cกลุ่มสืบทอดจากตัวเองไม่ได้", "&cUm grupo nao pode herdar de si mesmo"),
    ("meta_set", "&aตั้ง meta &f{1} &a= &f{2} &aให้ &f{0} &aแล้ว", "&aMeta &f{1} &a= &f{2} &adefinida para &f{0}"),
    ("meta_unset", "&aเอา meta &f{1} &aออกจาก &f{0} &aแล้ว ({2} รายการ)", "&aMeta &f{1} &aremovida de &f{0} ({2})"),
    ("bad_meta_key", "&cชื่อ meta &f{0} &cใช้ไม่ได้ &7(ห้ามมีจุดหรือเว้นวรรค)", "&cA chave de meta &f{0} &cnao e permitida &7(sem pontos ou espacos)"),
    ("prefix_set", "&aตั้ง {1} ลำดับ &f{2} &aเป็น &r{3}&a ให้ &f{0} &aแล้ว", "&aDefinido {1} &f{2} &acomo &r{3}&a para &f{0}"),
    ("prefix_removed", "&aเอา {1} ออกจาก &f{0} &aแล้ว ({2} รายการ)", "&aRemovido {1} de &f{0} ({2})"),
    ("too_long", "&cข้อความยาวเกิน {0} ตัวอักษร", "&cTexto maior que {0} caracteres"),
    ("promoted", "&aเลื่อน &f{0} &aบน track &f{1}&a: &f{2} &7→ &f{3}", "&aPromovido &f{0} &ana track &f{1}&a: &f{2} &7→ &f{3}"),
    ("demoted", "&aลด &f{0} &aบน track &f{1}&a: &f{2} &7→ &f{3}", "&aRebaixado &f{0} &ana track &f{1}&a: &f{2} &7→ &f{3}"),
    ("track_joined", "&aใส่ &f{0} &aในกลุ่มแรกของ track &f{1}&a: &f{2}", "&aColocado &f{0} &ano primeiro grupo da track &f{1}&a: &f{2}"),
    ("track_left", "&aเอา &f{0} &aออกจากกลุ่มแรกของ track &f{1} &a(&f{2}&a) แล้ว", "&aTirado &f{0} &ado primeiro grupo da track &f{1} &a(&f{2}&a)"),
    ("track_end", "&e{0} อยู่กลุ่มสูงสุดของ track &f{1} &eแล้ว", "&e{0} ja esta no fim da track &f{1}"),
    ("track_not_on", "&e{0} ไม่ได้อยู่ในกลุ่มใดของ track &f{1}", "&e{0} nao esta em nenhum grupo da track &f{1}"),
    ("track_ambiguous", "&c{0} อยู่หลายกลุ่มของ track &f{1} &cจึงเลื่อนไม่ได้ เอาออกให้เหลือกลุ่มเดียวก่อน", "&c{0} esta em varios grupos da track &f{1}&c; deixe so um antes de mover"),
    ("track_empty", "&ctrack &f{0} &cยังไม่มีกลุ่ม", "&cA track &f{0} &cnao tem grupos"),
    ("track_missing", "&ctrack &f{0} &cมีกลุ่ม &f{1} &cที่ไม่มีอยู่แล้ว", "&cA track &f{0} &ccita o grupo &f{1}&c, que nao existe"),
    ("cloned", "&aคัดลอกทุกอย่างของ &f{0} &aไปให้ &f{1} &aแล้ว ({2} รายการ)", "&aCopiado tudo de &f{0} &apara &f{1} ({2} nodes)"),
    ("showtracks", "&bTrack ที่ &f{0} &bอยู่: &f{1}", "&bTracks de &f{0}&b: &f{1}"),
    // groups
    ("group_exists", "&cมีกลุ่ม &f{0} &cอยู่แล้ว", "&cO grupo &f{0} &cja existe"),
    ("group_created", "&aสร้างกลุ่ม &f{0} &aแล้ว", "&aGrupo &f{0} &acriado"),
    ("group_deleted", "&aลบกลุ่ม &f{0} &aแล้ว (ถอดออกจากผู้เล่น กลุ่มอื่น และ track ด้วย)", "&aGrupo &f{0} &aapagado &a(tambem tirado de jogadores, grupos e tracks)"),
    ("group_default", "&cกลุ่ม &f{0} &cเป็นกลุ่มเริ่มต้น ลบหรือเปลี่ยนชื่อไม่ได้", "&cO grupo &f{0} &ce o grupo padrao e nao pode ser apagado nem renomeado"),
    ("group_renamed", "&aเปลี่ยนชื่อกลุ่ม &f{0} &aเป็น &f{1} &aแล้ว", "&aGrupo &f{0} &arenomeado para &f{1}"),
    ("group_cloned", "&aคัดลอกกลุ่ม &f{0} &aเป็น &f{1} &aแล้ว", "&aGrupo &f{0} &aclonado como &f{1}"),
    ("weight_set", "&aตั้งน้ำหนักของ &f{0} &aเป็น &f{1} &aแล้ว", "&aPeso de &f{0} &adefinido como &f{1}"),
    ("display_set", "&aตั้งชื่อแสดงของ &f{0} &aเป็น &f{1} &aแล้ว", "&aNome de exibicao de &f{0} &adefinido como &f{1}"),
    ("groups_title", "&bกลุ่มทั้งหมด &7({0})", "&bGrupos &7({0})"),
    ("members_title", "&bสมาชิกของ &f{0}", "&bMembros de &f{0}"),
    ("members_users", " &7ผู้เล่น ({0}): &f{1}", " &7Jogadores ({0}): &f{1}"),
    ("members_groups", " &7กลุ่ม ({0}): &f{1}", " &7Grupos ({0}): &f{1}"),
    // tracks
    ("track_exists", "&cมี track &f{0} &cอยู่แล้ว", "&cA track &f{0} &cja existe"),
    ("track_created", "&aสร้าง track &f{0} &aแล้ว", "&aTrack &f{0} &acriada"),
    ("track_deleted", "&aลบ track &f{0} &aแล้ว", "&aTrack &f{0} &aapagada"),
    ("tracks_title", "&bTrack ทั้งหมด &7({0})", "&bTracks &7({0})"),
    ("track_info", "&bTrack &f{0}&b: &f{1}", "&bTrack &f{0}&b: &f{1}"),
    ("track_changed", "&atrack &f{0} &aตอนนี้: &f{1}", "&aTrack &f{0} &aagora: &f{1}"),
    ("track_has", "&etrack &f{0} &eมีกลุ่ม &f{1} &eอยู่แล้ว", "&eA track &f{0} &eja tem &f{1}"),
    ("track_hasnt", "&etrack &f{0} &eไม่มีกลุ่ม &f{1}", "&eA track &f{0} &enao tem &f{1}"),
    ("track_renamed", "&aเปลี่ยนชื่อ track &f{0} &aเป็น &f{1} &aแล้ว", "&aTrack &f{0} &arenomeada para &f{1}"),
    ("track_cloned", "&aคัดลอก track &f{0} &aเป็น &f{1} &aแล้ว", "&aTrack &f{0} &aclonada como &f{1}"),
    ("track_long", "&ctrack มีได้ไม่เกิน 64 กลุ่ม", "&cUma track tem no maximo 64 grupos"),
    // general
    ("info_title", "&bPerms &f{0} &7· ระบบสิทธิ์ของ MCSV สำหรับ Pumpkin", "&bPerms &f{0} &7· permissoes da MCSV para Pumpkin"),
    ("info_counts", " &7กลุ่ม &f{0} &7· ผู้เล่นที่มีข้อมูล &f{1} &7· track &f{2} &7· ชื่อที่รู้จัก &f{3}", " &7Grupos &f{0} &7· jogadores com dados &f{1} &7· tracks &f{2} &7· nomes conhecidos &f{3}"),
    ("info_runtime", " &7ผู้เล่นออนไลน์ที่คำนวณไว้ &f{0} &7· ตรวจสิทธิ์ &f{1} &7ครั้ง (Perms ตอบ &f{2}&7) · verbose &f{3}", " &7Jogadores online calculados &f{0} &7· verificacoes &f{1} &7(respondidas pelo Perms &f{2}&7) · ouvintes verbose &f{3}"),
    ("info_resend", " &7ส่งรายการคำสั่งให้ client ใหม่ &f{0} &7ครั้ง เฉลี่ย &f{1} &7ms ต่อครั้ง", " &7Lista de comandos reenviada &f{0} &7vezes, &f{1} &7ms cada em media"),
    ("info_files", " &7ไฟล์: &fplugins/data/perms/ &7(groups/, users/, tracks.toml, config.toml) แก้แล้ว &f/lp sync", " &7Arquivos: &fplugins/data/perms/ &7(groups/, users/, tracks.toml, config.toml); edite e depois &f/lp sync"),
    ("synced", "&aโหลดข้อมูลจากไฟล์ใหม่แล้ว: กลุ่ม &f{0} &aผู้เล่น &f{1} &atrack &f{2}", "&aRecarregado do disco: &f{0} &agrupos, &f{1} &ajogadores, &f{2} &atracks"),
    ("sync_bad", "&eอ่านไฟล์นี้ไม่ได้ จึงข้าม: &f{0}", "&eNao deu para ler este arquivo, pulado: &f{0}"),
    ("tree_title", "&bnode ที่รู้จัก &7({0}){1}", "&bNodes conhecidos &7({0}){1}"),
    ("tree_scope", " &7ขึ้นต้นด้วย &f{0}", " &7comecando com &f{0}"),
    ("tree_hint", " &7รายการนี้มาจาก node ที่ถูกตรวจตั้งแต่เปิดเซิร์ฟเวอร์และ node ในข้อมูล (Pumpkin ไม่มีรายการ node ให้ปลั๊กอินอ่าน)", " &7Esta lista sao os nodes verificados desde que o servidor iniciou mais os nodes nos dados (o Pumpkin nao da lista de nodes aos plugins)"),
    ("search_title", "&bผู้ที่มี &f{0}&b: {1} รายการ", "&bQuem tem &f{0}&b: {1}"),
    ("search_line", " &7- {0} &f{1}&7: {2}", " &7- {0} &f{1}&7: {2}"),
    ("word_user", "ผู้เล่น", "jogador"),
    ("word_group", "กลุ่ม", "grupo"),
    ("word_prefix", "prefix", "prefixo"),
    ("word_suffix", "suffix", "sufixo"),
    ("bad_file", "&cชื่อไฟล์ &f{0} &cใช้ไม่ได้ &7(ตัวอักษร ตัวเลข _ - ไม่เกิน 40 ตัว)", "&cO nome de arquivo &f{0} &cnao e permitido &7(letras, numeros, _ -, no maximo 40)"),
    ("exported", "&aส่งออกแล้ว: &fplugins/data/perms/exports/{0} &7(กลุ่ม {1}, ผู้เล่น {2}, track {3})", "&aExportado: &fplugins/data/perms/exports/{0} &7({1} grupos, {2} jogadores, {3} tracks)"),
    ("export_fail", "&cเขียนไฟล์ไม่ได้: &f{0}", "&cNao deu para gravar o arquivo: &f{0}"),
    ("import_missing", "&cไม่พบไฟล์ &fplugins/data/perms/exports/{0}", "&cArquivo nao encontrado &fplugins/data/perms/exports/{0}"),
    ("import_big", "&cไฟล์ใหญ่เกิน 16 MB", "&cO arquivo passa de 16 MB"),
    ("import_bad", "&cอ่านไฟล์ไม่ได้: &f{0}", "&cNao deu para ler o arquivo: &f{0}"),
    ("imported", "&aนำเข้าแล้ว: กลุ่ม &f{0} &aผู้เล่น &f{1} &atrack &f{2}{3}", "&aImportado: &f{0} &agrupos, &f{1} &ajogadores, &f{2} &atracks{3}"),
    ("import_replaced", " &7(แทนที่ข้อมูลเดิมทั้งหมด)", " &7(substituiu tudo o que havia aqui)"),
    ("verbose_on", "&aเปิด verbose แล้ว{0} &7· ปิดด้วย &f/lp verbose off", "&aVerbose ligado{0} &7· desligue com &f/lp verbose off"),
    ("verbose_filter", " &7กรอง: &f{0}", " &7filtro: &f{0}"),
    ("verbose_off", "&aปิด verbose แล้ว", "&aVerbose desligado"),
    ("editor_start", "&7กำลังเตรียมหน้าเว็บสำหรับแก้สิทธิ์…", "&7Preparando o editor web…"),
    ("editor_link", "&aเปิดลิงก์นี้เพื่อแก้สิทธิ์: &f{0} &7· ลิงก์ใช้ได้ 24 ชั่วโมง ใครมีลิงก์ก็เห็นข้อมูลสิทธิ์ได้ อย่าแชร์ · แก้เสร็จกด บันทึก แล้วนำคำสั่งที่หน้าเว็บให้มาพิมพ์ที่นี่{1}", "&aAbra este link para editar: &f{0} &7· vale por 24 horas e quem tiver o link pode ler os dados de permissao, entao nao compartilhe · ao terminar clique em Save e rode aqui o comando que a pagina mostrar{1}"),
    ("editor_left", " &e(ผู้เล่น {0} คนไม่ได้อยู่ในหน้าเว็บเพราะข้อมูลใหญ่เกิน แก้คนเหล่านั้นด้วยคำสั่ง /lp user)", " &e({0} jogadores nao estao na pagina porque os dados sao grandes demais; edite esses com /lp user)"),
    ("editor_off", "&eเซิร์ฟนี้ยังไม่ได้ตั้งหน้าเว็บแก้สิทธิ์ &7· ใส่ที่อยู่ของบริการใน &feditor-url &7ของ &fplugins/data/perms/config.toml &7แล้ว &f/lp sync &7หรือใช้คำสั่ง &f/lp &7แทน", "&eNenhum editor web configurado neste servidor &7· coloque o endereco de um servico de editor em &feditor-url &7de &fplugins/data/perms/config.toml&7, depois &f/lp sync&7, ou use os comandos &f/lp"),
    ("editor_fail", "&cติดต่อหน้าเว็บแก้สิทธิ์ไม่ได้: &f{0} &7· ลองใหม่อีกครั้ง หรือใช้คำสั่ง &f/lp &7ไปก่อน", "&cNao deu para acessar o editor web: &f{0} &7· tente de novo, ou use os comandos &f/lp &7enquanto isso"),
    ("edits_code", "&cรหัสไม่ถูกต้อง &7(คัดลอกคำสั่งจากหน้าเว็บหลังกด บันทึก)", "&cIsso nao e um codigo &7(copie o comando da pagina depois de clicar em Save)"),
    ("edits_fetch", "&7กำลังดึงการแก้ไขจากหน้าเว็บ…", "&7Buscando as alteracoes do editor web…"),
    ("edits_done", "&aนำการแก้ไขจากหน้าเว็บมาใช้แล้ว: กลุ่ม &f{0} &aผู้เล่น &f{1} &atrack &f{2} &aลบ &f{3}{4}", "&aAlteracoes do editor web aplicadas: &f{0} &agrupos, &f{1} &ajogadores, &f{2} &atracks, &f{3} &aapagados{4}"),
    ("edits_fail", "&cนำการแก้ไขมาใช้ไม่ได้: &f{0}", "&cNao deu para aplicar as alteracoes: &f{0}"),
    ("edits_gone", "&cไม่พบการแก้ไขรหัสนี้ &7(หมดอายุหรือพิมพ์ผิด กด บันทึก ในหน้าเว็บใหม่อีกครั้ง)", "&cNenhuma alteracao com esse codigo &7(expirou ou foi digitado errado; clique em Save na pagina de novo)"),
    ("web_busy", "&eกำลังติดต่อหน้าเว็บอยู่ รอสักครู่แล้วลองใหม่", "&eAinda falando com o editor web; tente de novo daqui a pouco"),
    ("help_title", "&bPerms &f{0} &7· คำสั่ง (ไวยากรณ์เดียวกับ LuckPerms)", "&bPerms &f{0} &7· comandos (sintaxe do LuckPerms)"),
    ("sync_entry", "&eรายการนี้ใช้ไม่ได้ จึงข้าม: &f{0}", "&eEsta entrada nao e valida, pulada: &f{0}"),
    ("import_refused", " &e(ข้าม {0} รายการที่ไม่ถูกต้อง)", " &e({0} entradas nao eram validas e foram puladas)"),
    ("temp_exists", "&c{0} มี &f{1} &cแบบชั่วคราวอยู่แล้ว &7(ตัวเลือก deny)", "&c{0} ja tem &f{1} &ctemporario &7(modificador deny)"),
    ("meta_set_temp", "&aตั้ง meta &f{1} &a= &f{2} &aให้ &f{0} &aแล้ว{3}", "&aMeta &f{1} &a= &f{2} &adefinida para &f{0}{3}"),
    ("prefix_set_temp", "&aตั้ง {1} ลำดับ &f{2} &aเป็น &r{3}&a ให้ &f{0} &aแล้ว{4}", "&aDefinido {1} &f{2} &acomo &r{3}&a para &f{0}{4}"),
    ("primary_auto", "&ePerms ไม่เก็บกลุ่มหลักแยก: กลุ่มหลักคือกลุ่มที่น้ำหนักมากที่สุดของผู้เล่น เปลี่ยนด้วย &f/lp group <กลุ่ม> setweight &eหรือ &fparent set", "&eO Perms nao guarda grupo principal: e o grupo de maior peso do jogador. Mude com &f/lp group <grupo> setweight &eou &fparent set"),
    ("guard_regex", "&cnode แบบ regex (r=) ตั้งหรือถอนได้เฉพาะ console หรือ op ระดับ 4", "&cNodes regex (r=) so podem ser definidos ou removidos pelo console ou por um operador nivel 4"),
    ("log_title", "&bบันทึกการแก้ไข &7หน้า &f{0}&7/&f{1} &7({2} รายการ)", "&bLog de acoes &7pagina &f{0}&7/&f{1} &7({2} entradas)"),
    ("log_line", " &7#{0} &8{1} &b{2} &7[{3}] &f{4}&7: {5}", " &7#{0} &8{1} &b{2} &7[{3}] &f{4}&7: {5}"),
    ("ago", "{0}ที่แล้ว", "{0} atras"),
    ("log_empty", "&7ยังไม่มีบันทึกที่ตรงกับที่ค้น", "&7Nenhuma entrada do log bate com a busca"),
    ("log_console", "&econsole เห็นทุกการแก้ไขในบรรทัด log ของเซิร์ฟเวอร์อยู่แล้ว", "&eO console ja ve cada edicao no log do servidor"),
    ("log_notify_on", "&aจะแจ้งคุณเมื่อมีคนแก้สิทธิ์", "&aVoce sera avisado quando alguem editar permissoes"),
    ("log_notify_off", "&aจะไม่แจ้งคุณเมื่อมีคนแก้สิทธิ์แล้ว", "&aVoce nao sera mais avisado quando alguem editar permissoes"),
    ("log_notice", "&8[&bPerms log&8]&r &b{0} &7[{1}] &f{2}&7: {3}", "&8[&bPerms log&8]&r &b{0} &7[{1}] &f{2}&7: {3}"),
    ("bulk_none", "&eไม่มี node ที่ตรงเงื่อนไข ไม่มีอะไรเปลี่ยน", "&eNenhum node bate; nada mudaria"),
    ("bulk_preview", "&eจะแก้ &f{0} &enode ใน &f{1} &eกลุ่มหรือผู้เล่น &7· ยืนยันภายใน 60 วินาทีด้วย &f/lp bulkupdate confirm {2}", "&eIsso mudaria &f{0} &enodes em &f{1} &egrupos ou jogadores &7· confirme em ate 60 segundos com &f/lp bulkupdate confirm {2}"),
    ("bulk_done", "&aแก้แล้ว &f{0} &anode ใน &f{1} &aกลุ่มหรือผู้เล่น", "&aAlterados &f{0} &anodes em &f{1} &agrupos ou jogadores"),
    ("bulk_no_pending", "&cไม่มีรายการรอยืนยันที่ตรงรหัสนี้ (หรือหมดเวลาแล้ว) สั่ง bulkupdate ใหม่อีกครั้ง", "&cNenhum bulkupdate pendente com esse id (ou o tempo acabou); rode bulkupdate de novo"),
    ("save_fail", "&cบันทึกไฟล์ไม่สำเร็จ {0} ไฟล์ ตรวจสิทธิ์เขียนของโฟลเดอร์ plugins/data/perms", "&cFalha ao gravar {0} arquivos; confira se plugins/data/perms pode ser gravado"),
];

/// Lines of `/lp help`, the same in both languages apart from the notes.
pub const HELP: &[&str] = &[
    "user <name> info | permission … | parent … | meta … | promote <track> | demote <track> | clear | clone <other> | showtracks",
    "group <group> info | permission … | parent … | meta … | setweight <n> | setdisplayname <name> | rename <new> | clone <new> | listmembers | showtracks | clear",
    "… permission info | set <node> [true|false] [context…] | unset <node> [context…] | settemp <node> <true|false> <duration> [accumulate|replace|deny] [context…] | unsettemp <node> | check <node> | checkinherits <node> | clear",
    "… parent info | set <group> | add <group> [context…] | remove <group> | addtemp <group> <duration> [accumulate|replace|deny] | removetemp <group> | settrack <track> <group> | cleartrack <track> | clear",
    "… meta info | set <key> <value> | unset <key> | settemp <key> <value> <duration> | unsettemp <key> | setprefix|addprefix <priority> <text> | removeprefix <priority> | settempprefix|addtempprefix <priority> <text> <duration> | removetempprefix <priority> | (the same with suffix) | clear",
    "creategroup <name> [weight] | deletegroup <name> | listgroups",
    "createtrack <name> | deletetrack <name> | listtracks | track <track> info | append <group> | insert <group> <pos> | remove <group> | clear | rename <new> | clone <new>",
    "info | sync | check <user> <node> | tree [scope] | search <node> | export <file> | import <file> [--replace] | verbose on|off [filter] | editor | applyedits <code>",
    "log recent [user] [page] | search <text> [page] | userhistory <user> | grouphistory <group> | trackhistory <track> | notify [on|off]",
    "bulkupdate <all|users|groups> delete \"permission == <node>\" | update permission <new> \"permission ~~ <pattern>\" | confirm <id>",
    "nodes: a.b.* wildcard · r=<regex> · a.(x|y) and a.(1-5) shorthand",
];

pub fn text(th: bool, key: &str) -> &'static str {
    TEXT.iter().find(|(k, _, _)| *k == key).map_or("??", |(_, t, e)| if th { t } else { e })
}

/// Fill `{0}` … `{9}` in one pass, so a value that itself holds `{1}` is never filled again.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + args.iter().map(|a| a.len()).sum::<usize>());
    let b = template.as_bytes();
    let mut i = 0;
    let mut from = 0;
    while i + 2 < b.len() {
        if b[i] == b'{' && b[i + 1].is_ascii_digit() && b[i + 2] == b'}' {
            out.push_str(&template[from..i]);
            out.push_str(args.get((b[i + 1] - b'0') as usize).copied().unwrap_or(""));
            i += 3;
            from = i;
        } else {
            i += 1;
        }
    }
    out.push_str(&template[from..]);
    out
}

pub fn msg(th: bool, key: &str, args: &[&str]) -> String {
    fill(text(th, key), args)
}

/// Why a request to the web editor failed, in words an owner can act on. `raw` is what the
/// HTTP client or the status line said (`ErrorCode::DnsError(…)`, `HTTP 429`, `timed out`).
pub fn net_reason(th: bool, raw: &str) -> String {
    let low = raw.to_ascii_lowercase();
    let pick = |thai: &str, english: &str| (if th { thai } else { english }).to_owned();
    if low.contains("dns") {
        pick("เซิร์ฟหาที่อยู่ของหน้าเว็บไม่เจอ (DNS ใช้ไม่ได้ชั่วคราว)", "o servidor nao achou o endereco da pagina (DNS)")
    } else if low.contains("timed out") || low.contains("timeout") {
        pick("หมดเวลารอคำตอบ", "sem resposta a tempo")
    } else if low.contains("refused") || low.contains("unreachable") || low.contains("reset") {
        pick("เชื่อมต่อออกเน็ตไม่ได้", "nao deu para conectar")
    } else if low.contains("http 429") {
        pick("ส่งบ่อยเกินไป รอสักครู่", "pedidos demais, espere um pouco")
    } else if low.contains("http 413") {
        pick("ข้อมูลใหญ่เกินไป", "os dados sao grandes demais")
    } else if let Some(code) = low.strip_prefix("http ").filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_digit())) {
        pick(&format!("หน้าเว็บตอบรหัส {code}"), &format!("a pagina respondeu {code}"))
    } else {
        // Whatever it is, short and without the debug punctuation
        let plain: String = raw.chars().filter(|c| !matches!(c, '{' | '}' | '"' | '(' | ')') && !c.is_control()).take(60).collect();
        if plain.trim().is_empty() { pick("ไม่ทราบสาเหตุ", "motivo desconhecido") } else { plain.trim().to_owned() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_errors_read_like_words() {
        let dns = "ErrorCode::DnsError(DnsErrorPayload { rcode: Some(\"address not available\"), info_code: Some(0) })";
        assert_eq!(net_reason(false, dns), "o servidor nao achou o endereco da pagina (DNS)");
        assert!(net_reason(true, dns).contains("DNS") && !net_reason(true, dns).contains("ErrorCode"));
        assert_eq!(net_reason(false, "timed out"), "sem resposta a tempo");
        assert_eq!(net_reason(false, "ErrorCode::ConnectionRefused"), "nao deu para conectar");
        assert_eq!(net_reason(false, "HTTP 429"), "pedidos demais, espere um pouco");
        assert_eq!(net_reason(false, "HTTP 413"), "os dados sao grandes demais");
        assert_eq!(net_reason(false, "HTTP 502"), "a pagina respondeu 502");
        assert_eq!(net_reason(true, "HTTP 502"), "หน้าเว็บตอบรหัส 502");
        assert_eq!(net_reason(false, "ErrorCode::Odd(Thing { \"x\" })"), "ErrorCode::OddThing  x");
        assert_eq!(net_reason(false, "{}"), "motivo desconhecido");
        assert!(net_reason(false, &"x".repeat(500)).len() == 60);
    }

    #[test]
    fn fill_is_single_pass() {
        assert_eq!(fill("a {0} b {1}", &["{1}", "x"]), "a {1} b x");
        assert_eq!(fill("{0}", &["v"]), "v");
        assert_eq!(fill("no holes", &["v"]), "no holes");
        assert_eq!(fill("{0}{0}{2}", &["v"]), "vv");
        assert_eq!(fill("ไทย {0} ไทย", &["ก"]), "ไทย ก ไทย");
        assert_eq!(fill("{x} {", &[]), "{x} {");
    }

    #[test]
    fn both_languages_complete() {
        let mut seen = std::collections::HashSet::new();
        for (key, th, en) in TEXT {
            assert!(seen.insert(*key), "duplicate key {key}");
            assert!(!th.is_empty() && !en.is_empty(), "{key}");
            // the same holes in both languages
            for n in 0..10 {
                let hole = format!("{{{n}}}");
                assert_eq!(th.contains(&hole), en.contains(&hole), "{key} {hole}");
            }
            assert!(!th.contains('—') && !en.contains('—'), "{key}: no em dash");
        }
        assert_eq!(text(true, "missing"), "??");
    }
}
