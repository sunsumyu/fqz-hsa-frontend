//! ⚖️ 法律辩法智能体页面 (Legal Dialectic Agent)
//! 民商事诉讼（民间借贷 / 买卖合同）三段论推理 + 红蓝攻防 + 神经符号门禁。
//! 后端: POST /agent/chat (modelId = "legal-agent")，复用 ProtocolDecoder 解析 ENGINE/STATUS/RESOURCE 协议包。

use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlInputElement, Event};
use crate::api::agent_session::{AgentEvent, ProtocolDecoder};
use crate::utils::audit_markdown::render_markdown;

const LEGAL_MODEL_ID: &str = "legal-agent";

/// 推演流水线阶段
const STAGES: [(&str, &str); 5] = [
    ("📋", "事实认定"),
    ("🎯", "争议焦点"),
    ("⚔️", "红蓝对抗"),
    ("🛡️", "法理门禁"),
    ("⚖️", "法官心证"),
];

/// 🏛️ 法律 Agent 四大核心业务功能模式
const FUNCTIONAL_MODES: [(&str, &str, &str, &str); 4] = [
    ("dialectic", "⚖️ 诉讼辩法推演", "5阶段法庭审理三段论 · 事实证据审查 · 红蓝攻防 · 神经符号门禁 · 法官终审心证", "#8a6d3b"),
    ("contract_review", "🔍 合同智能审查", "逐条合规排雷 · 违约责任失衡 · 4倍LPR与管辖陷阱排查 · 可替换Redline红线", "#0958d9"),
    ("contract_draft", "📝 规范合同起草", "民法典规范合规 · 借条/租赁/买卖/劳动合同/正式催款律师函一键生成", "#389e0d"),
    ("consultation", "💬 诉前协商咨询", "纠纷法律关系定性 · 阶梯式谈判话术 · 微信短信取证模板 · 司法确认零成本执行", "#722ed1"),
];

/// 合同审查专属案例
const REVIEW_SAMPLE_CASES: [(&str, &str); 4] = [
    (
        "借款合同 · 36%高利与超额违约金",
        "借款协议：甲方出借50万元给乙方，借期1年，约定年利率36%。若乙方逾期未归还，甲方有权按每日1%计付逾期违约金，并单方扣除全部履约保证金一概不退，双方发生争议由甲方指定住所地法院管辖。请审查本合同中的法律漏洞与违约金红线风险并提供Redline修订方案。",
    ),
    (
        "房屋租赁 · 霸王免责与押金没收",
        "商铺租赁协议：承租人中途提前退租的，出租人有权直接没收全部押金，且承租人须赔偿剩余2年租期全部未付租金；出租人有权因自身需要随时单方解除合同，承租人放弃一切抗辩权与索赔权。请对该条款进行效力诊断与Redline合规修改。",
    ),
    (
        "买卖合同 · 验收异议缺失与管辖陷阱",
        "工业品购销协议：供货方送货至买方仓库即视为交付合格；买方须在发票开具后3日内结清全款，逾期每日加收5‰滞纳金；因本协议产生争议，由供货方关联公司所在地（异地）仲裁委员会仲裁裁决。请排查买方风险并提出修订条款。",
    ),
    (
        "建设工程 · 背靠背付款霸王条款",
        "分包合同约定：总包方支付分包工程款以发包人实际向总包方足额划拨相应工程款为前提条件（背靠背条款）；若发包人未向总包方付款，分包人不得向总包方主张任何款项。请分析该条款法律效力并出具红线修改方案。",
    ),
];

/// 合同起草专属模版需求
const DRAFT_SAMPLE_CASES: [(&str, &str); 4] = [
    (
        "民间借贷 · 4倍LPR合规借据协议",
        "请帮我起草一份正规民间借贷借款合同：出借人张三借给借款人李四现金20万元，借款期限1年，利息严格遵守国家法定4倍LPR保护红线，明确约定按期付息、违约金计算标准、守约方维权律师费承担与出借人所在地管辖法院。",
    ),
    (
        "房屋租赁 · 住宅/商铺租赁合规范本",
        "请起草一份房屋租赁合同：租期2年，月租金6000元，押一付三，明确水电气物业费交接确认、房屋损坏维修责任划分、法定6个月转租异议期及守约方维权成本承担条款。",
    ),
    (
        "买卖供销 · 工业品采购合同",
        "请起草一份机械设备采购供销合同：合同总价35万元，分阶段按预付款30%、货到初验合格付60%、质保金10%支付，明确7日外观验收异议期、质量保修期、逾期违约金与供货方所在地管辖。",
    ),
    (
        "商事清收 · 正式催款律师函/告知函",
        "请起草一份正式商事催收告知律师函：催告某建设工程公司于5个工作日内清偿拖欠的80万元材料款，若逾期我方将启动司法立案并同步申请诉前财产保全冻结其银行基本户及应收账款，追偿全部律师费与违约金。",
    ),
];

/// 诉前咨询与协商专属场景
const CONSULTATION_SAMPLE_CASES: [(&str, &str); 4] = [
    (
        "欠款追讨 · 借款即将满3年如何微信取证",
        "朋友3年前向我借了10万元，当时出具了借条但期限快满了，期间一直微信口头答应但未还款，现在微信回复变慢。我手里有银行转账单和旧借条。请问我该如何在诉前通过微信沟通固定欠款并中断诉讼时效？诉前调解和司法确认有什么优势？",
    ),
    (
        "劳动争议 · 公司未签合同突击辞退谈判",
        "我在某科技公司工作了10个月，公司一直未与我签订书面劳动合同。上周HR在微信突然口头通知辞退并移出工作群。我手里有每月银行工资流水和钉钉打卡记录。请指导我如何在诉前协商中拿到未签合同二倍工资差额及违法辞退赔偿金，并提供谈判话术。",
    ),
    (
        "租赁纠纷 · 房东以自然损耗强扣押金交涉",
        "租期届满退租后，房东以墙面自然发黄、地板有轻微划痕为由，强行扣留全部5000元押金不退。我该如何通过微信和书面告知函向房东依法交涉施压，要求其全额退还押金？请出具可直接复制的交涉话术模版。",
    ),
    (
        "商事货款 · 对方推诿拖欠如何阶梯施压促和",
        "买方签收了价值20万元的货物后已拖欠货款达半年，每次催讨都以'上游没回款'为由拖延。请问如何制定一套既能保全证据又能施压促和的阶梯式沟通策略？分期和解协议需要约定哪些防坑条款？",
    ),
];

/// 业务人群角色身份定义
const USER_ROLES: [(&str, &str, &str, &str); 5] = [
    ("judge", "⚖️ 中立法官", "中立裁判 · 要件核验 · 类案裁判心证", "#8a6d3b"),
    ("plaintiff", "⚔️ 原告律师", "诉求进攻 · 强化请求权 · 保全索赔", "#389e0d"),
    ("defendant", "🛡️ 被告律师", "防御反击 · 证据挑刺 · 时效狙击", "#cf1322"),
    ("corporate", "🏢 企业法务", "追偿风控 · 成本收益 · 催款律师函", "#722ed1"),
    ("citizen", "🤝 大众维权", "通俗维权 · 白话解答 · 避坑指引", "#0958d9"),
];

/// 示例案情
const SAMPLE_CASES: [(&str, &str); 8] = [
    (
        "民间借贷 · 高息+时效",
        "张三于2021年3月向李四借款10万元并出具借条，约定年利率36%，借期1年，有银行转账凭证。到期后李四一直未催告，现已逾期3年半。李四起诉张三要求归还本金及全部利息。",
    ),
    (
        "民间借贷 · 仅有借条",
        "王五持有赵六出具的借条一张，载明借款5万元，但王五称系现金交付，无转账记录和收条。赵六抗辩称该款项实为合伙投资款而非借款。王五起诉要求赵六还款。",
    ),
    (
        "买卖合同 · 违约金",
        "原告与被告签订买卖合同，约定被告收货后30日内支付货款20万元，逾期按日万分之五计付违约金。被告已签收全部货物但迟延付款120天，原告起诉要求支付货款及违约金。",
    ),
    (
        "买卖合同 · 自相矛盾",
        "原告主张双方签订的买卖合同违反强制性规定，请求确认合同无效并返还已付货款；同时又主张被告按合同约定支付违约金5万元。",
    ),
    (
        "建设工程 · 实际施工人追索",
        "实际施工人王某挂靠具备一级资质的建工集团承建某商住楼主体结构，工程已竣工验收合格并交付发包人使用。建工集团尚欠王某工程款120万元，发包人尚欠建工集团工程款150万元。王某起诉建工集团支付工程款，并请求发包人在欠付工程款范围内承担直接清偿责任。",
    ),
    (
        "劳动争议 · 二倍工资与辞退",
        "李某于2023年6月入职某科技公司从事研发工作，月薪1.5万元，公司一直未与其签订书面劳动合同。2024年4月，公司在未履行法定通知程序且无正当理由的情况下直接将李某移出工作群并单方辞退。李某向劳动人事争议仲裁委员会申请仲裁，请求裁决公司支付未签劳动合同二倍工资差额及违法解除劳动合同赔偿金（2N）。",
    ),
    (
        "交通事故 · 交强险先行赔偿",
        "张某驾驶小客车与李某驾驶电动车相撞致李某锁骨骨折伤残，交警认定张某负主责（80%），李某负次责（20%）。涉案机动车在甲财险公司投保交强险和100万元商业三者险。李某产生医疗费5.2万元、伤残赔偿金16万元，起诉要求甲财险公司在交强险和商业险内赔偿，不足部分由张某承担。甲财险公司抗辩称李某有20%过错，交强险内医疗费和伤残金均应扣减20%。",
    ),
    (
        "房屋租赁 · 提前退租扣减押金",
        "承租人陈某租赁李某临街商铺开餐饮店，租赁期限3年，月租金2万元，缴纳押金4万元（2个月租金）。经营1年后因亏损陈某书面通知解约并腾空交钥匙退房。李某主张没收全部4万元押金，并要求陈某额外赔偿剩余2年全部未付租金48万元及违约金10万元。陈某答辩称已配合退房，房东已在1个月后重新挂牌出租，违约金过高请求法院依法调减。",
    ),
];

/// 🗄️ 证据凭证仓库 (真实法律票据与凭证文本，支持一键填入与复制质证)
const EVIDENCE_REPOSITORY: [(&str, &str, &str, &str); 10] = [
    (
        "📜 规范借据原件 (借条)",
        "书证 · 借贷合意",
        "主体明确、金额大写规范、借期1年、约定年利率12%（合规未超4倍LPR）、借款人签字捺印。",
        "【证据一：借条原件文本】\n借条\n为经营周转需要，借款人张三（身份证号：110101198505011234）今向出借人李四（身份证号：110101198803025678）借到现金人民币200,000元整（大写：贰拾万元整）。\n约定借款期限：自2023年5月10日起至2024年5月9日止，共计1年。\n约定年利率：12%，到期一次性还本付息。\n如发生争议，由出借人所在地人民法院管辖；借款人承担出借人为主张债权产生的一切诉讼费、律师费。\n借款人（签字捺印）：张三\n签署日期：2023年5月10日",
    ),
    (
        "🏦 招商银行电子回单 (交付凭证)",
        "电子数据 · 款项交付",
        "载明回单编号、金额20万元、收款人张三、转账用途明确标注'借款本金交付'，彻底击破投资款抗辩。",
        "【证据二：招商银行转账电子回单】\n中国招商银行 网上银行电子回单\n电子回单号：20230510-CMB-88392019\n付款人全称：李四\n付款人账号：6225 8801 **** 1290\n收款人全称：张三\n收款人账号：6214 8302 **** 8812\n收款人开户行：招商银行北京分行营业部\n币种及金额：人民币 ￥200,000.00（大写：贰拾万元整）\n转账时间：2023-05-10 14:28:36\n业务类型：普通行内转账\n转账用途/附言：张三借款本金交付\n交易状态：转账成功",
    ),
    (
        "📑 借据+银行转账 (完整证据链)",
        "组合凭证 · 实践合同生效",
        "借条（合意）与银行电子回单（交付）相互印证，符合民法典第679条实践合同要件，支持法官直接出具胜诉心证。",
        "【原告补充提交完整证据链清单】\n\n【证据一：借条原件文本】\n借条：为经营周转需要，借款人张三向出借人李四借到人民币200,000元整（大写：贰拾万元整），约定借期自2023年5月10日至2024年5月9日，年利率12%。借款人（签字捺印）：张三，日期：2023年5月10日。\n\n【证据二：银行转账电子回单文本】\n中国招商银行电子回单（单号：20230510-CMB-88392019），付款人李四，收款人张三，转账金额￥200,000.00元，转账时间2023-05-10 14:28:36，用途附言：张三借款本金交付，状态：转账成功。\n\n上述两份凭证原件经当庭质证核验无误，借贷合意与款项实际交付事实清楚，请法官依法支持原告诉求。",
    ),
    (
        "💬 微信催款对账 (诉讼时效中断)",
        "电子数据 · 时效重新起算",
        "出借人到期催要还款，借款人自认债务并请求宽限一个月，构成诉讼时效中断（民法典第195条）。",
        "【证据三：微信聊天记录公证摘录文本】\n主体：出借人李四（微信号：lisi_biz）与 借款人张三（微信号：zhangsan_tech）\n取证方式：经公证处电子证据保全系统取证固化\n2024-05-15 10:20:15 李四：“张总，去年5月10日借你的20万借款今天刚到期，麻烦安排财务转回招行账户。”\n2024-05-15 11:05:42 张三：“李哥，实在不好意思！上游工程款这周还没回款，您再宽限一个月，到6月15日前我一定连本带息转给你，感谢理解！”\n2024-05-15 11:06:10 李四：“好，那就最迟6月15日结清。”",
    ),
    (
        "📦 物资送货签收单 (交货凭证)",
        "书证 · 买卖合同履行",
        "载明单号、货物规格批号、总价20万元、仓管员签字盖章，证明卖方已完全交货，买方逾期付款违约。",
        "【证据四：物资送货签收单文本】\n单据编号：SH-2023-08019\n供货单位：甲商贸有限公司    收货单位：乙建筑工程有限公司\n货物名称：HRB400螺纹钢筋 规格:Φ20\n交货数量：40吨   单价：5,000元/吨   总金额：200,000.00元（贰拾万元整）\n合同关联号：HT-2023-MM-052\n送货日期：2023年6月20日\n收货验收情况：货物外观及质保证书核验合格，全部入库签收。\n收货单位经办人（仓管签字）：王强（附乙公司项目部收货专用章）\n签收日期：2023年6月20日",
    ),
    (
        "⚠️ 反面测试 · 附言为合伙投资的转账单",
        "抗辩反证 · 法律关系不符",
        "反面测试凭证！银行回单附言赫然标注'合伙投资项目启动资金'，证明款项非民间借贷，支持被告抗辩。",
        "【证据五：工商银行电子回单文本（反面抗辩证据）】\n中国工商银行 网上银行电子回单\n回单编号：20230510-ICBC-99182301\n付款人：李四      收款人：张三\n转账金额：￥200,000.00元（人民币贰拾万元整）\n转账时间：2023-05-10 16:10:00\n转账用途/附言：共同合伙投资项目启动资金\n交易状态：转账成功\n\n被告据此抗辩：双方实际系合伙投资合作关系，该20万元系投资款而非借款，原告以民间借贷为由起诉无事实与法律依据，请求驳回原告全部诉讼请求。",
    ),
    (
        "🏗️ 建设工程结算审核书 (工程竣工与款项核算)",
        "书证 · 工程结算核验",
        "载明项目名称、五方联合竣工验收备案、审定总造价及发承包三方签字盖章，证明工程质量合格且欠付款项真实确定。",
        "【证据六：建设工程结算协议与审核书文本】\n工程名称：万成阳光里商业中心主体结构工程\n发包人（建设单位）：海蓝置业有限公司\n总承包人（施工单位）：中建天成建设工程有限公司\n实际施工人：王建国（身份证号：420106197508123456）\n工程质量核验：涉案主体工程已于2023年11月20日组织五方竣工验收合格，备案表编号：JG-2023-W108，已正式交付使用。\n结算审定总造价：人民币 18,500,000.00元\n欠付工程尾款：人民币 3,300,000.00元（其中分包对应王建国实际施工班组未结款为 1,200,000.00元；发包人海蓝置业尚欠总承包人 1,500,000.00元）\n发包人代表签字（盖章）：张海蓝（海蓝置业公章）\n总承包人代表签字（盖章）：刘中建（中建天成项目专用章）\n实际施工人签字：王建国\n签署日期：2024年1月15日",
    ),
    (
        "💼 考勤/工资流水/辞退通知 (劳动关系与违法解除)",
        "组合凭证 · 劳动关系与违法辞退",
        "银行代发工资流水、工作日考勤记录公证书、公司单方辞退通知微信/邮件，证明事实劳动关系及违法解除赔偿事实。",
        "【证据七：劳动关系存续与违法单方解除凭证文本】\n1. 《招商银行个人账户交易明细》（薪资代发）：\n   户名：李某，账号：6214 8302 **** 9912。2023年7月至2024年4月每月10日均有北京领航未来科技有限公司转账￥15,000.00元，摘要“职工月度薪资代发”。\n2. 《钉钉打卡考勤与审批流公证书》：\n   李某自2023年6月1日至2024年4月15日工作日打卡率达99%，并在研发工作群中持续接收审批指令。\n3. 《单方辞退通知与踢出工作群记录》：\n   2024年4月15日HR主管通知：“即日起解除劳动关系并移交权限”，未履行提前30日通知及征求工会意见法定程序，属于违法解除劳动合同。",
    ),
    (
        "🚗 交通事故认定书+发票 (定责与人身损害)",
        "公文书证 · 事故定责与损害",
        "交警主责80%/次责20%认定书、投保交强险保单、医疗费发票原件4.8万元、司法鉴定十级伤残，证明事实与赔偿项目。",
        "【证据八：道路交通事故责任认定书与人身损害鉴定文本】\n1. 《道路交通事故认定书》（简字[2023]第A0918号）：\n   事故时间：2023年9月10日 15:30；地点：朝阳区建国路辅路；机动车驾驶人张某驾驶京A*****小客车变道刮蹭李某电动自行车。交警大队认定：张某负事故主要责任（80%），李某负事故次要责任（20%）。\n2. 《机动车保险单》：\n   涉案车辆承保公司为甲财产保险股份有限公司北京分公司，交强险保单号：PICA2023-098123，商业三者险保额100万元含不计免赔。\n3. 《首都医科大学附属医院医疗费用发票与出院小结》：\n   原告李某住院18天，实际发生自费合规医疗费发票金额人民币 48,200.00元。\n4. 《司法鉴定意见书》（京司鉴[2024]医字第102号）：\n   李某锁骨骨折伴功能受限评定为道路交通事故十级伤残；误工期90日，护理期45日，营养期45日。",
    ),
    (
        "🏠 房屋租赁合同与退租移交单 (交验与腾退)",
        "书证 · 房屋交付与腾空交还",
        "租赁合同明确约定租期3年、月租2万、押金4万收据、承租人书面提前解约通知书及两方签字的房屋钥匙移交清单。",
        "【证据九：房屋租赁合同与退租移交单文本】\n1. 《房屋租赁合同》：\n   出租人李某与承租人陈某于2022年10月1日签署，租赁位于朝阳区某商铺，租期自2022年10月1日至2025年9月30日（3年），月租金20,000元，押金40,000元（两个月租金）。合同第9.2条约定：“承租人擅自提前退租的，押金不予退还，并须赔偿出租人相当于半年租金之违约金”。\n2. 《中国建设银行转账回单与押金收据》：\n   陈某向李某支付押金40,000元，李某出具加盖个人印章的《押金收条》。\n3. 《提前解约告知函与顺丰速运签收底单》：\n   陈某于2023年10月10日向李某邮寄解约函，告知因经营亏损于2023年10月31日提前腾退交房。\n4. 《房屋设施移交备忘录与钥匙交接单》：\n   双方于2023年10月31日现场清点水电物业费已结清，房屋装修保持完好，李某当场收回全部钥匙门禁卡。",
    ),
];

/// 🎭 多轮演练剧本 (结构化多轮攻防质证脚本，支持分步骤一键填入与复制)
struct MultiTurnScenario {
    title: &'static str,
    tag: &'static str,
    outcome: &'static str,
    steps: &'static [(&'static str, &'static str, &'static str)],
}

const MULTI_TURN_SCENARIOS: [MultiTurnScenario; 7] = [
    MultiTurnScenario {
        title: "民间借贷 · 借款否认与借据/流水反击",
        tag: "经典三轮 · 事实查明闭环",
        outcome: "第1轮缺物证被中断 → 第2轮出具借条与招行回单破除投资款抗辩 → 第3轮公证微信反击时效抗辩，法官支持胜诉。",
        steps: &[
            (
                "第 1 轮：原告起诉（口头陈述案情）",
                "陈述借款20万但未出示原件，预期系统主动中断要求补充材料。",
                "张三向李四借款20万元用于资金周转，双方签订《借款协议》并由张三出具借条一张，约定借期1年、年利率12%。李四当日通过银行转账支付20万元（留有银行回单）。到期后李四多次通过微信催告，张三抗辩称该20万元实为双方合作投资的本金分红款，并非民间借贷。现李四起诉张三要求归还本金及利息。",
            ),
            (
                "第 2 轮：举证质证（出示借据与转账回单）",
                "出具具象借据与回单文本，转账附言载明'借款本金交付'，击破被告合伙投资抗辩。",
                "【原告补充提交借条原件及银行电子回单文本】\n1. 《借条原件》：借款人张三于2023年5月10日亲笔签字捺印，载明向李四借到人民币200,000元整（大写：贰拾万元整），借期自2023年5月10日至2024年5月9日，年利率12%。\n2. 《招商银行网上银行电子回单》：回单编号20230510-CMB-88392019，转账时间2023-05-10 14:28:36，金额￥200,000.00元，收款人张三，转账附言明确记载为“张三借款本金交付”，交易状态转账成功。\n原告据此证明双方借贷合意成立且款项已实际足额交付，被告所谓“合作投资款”口头抗辩与客观银行回单附言严重相悖，请法官依法采信并支持原告诉求。",
            ),
            (
                "第 3 轮：诉讼时效抗辩反击（微信时效中断）",
                "针对被告追加的时效抗辩，出具微信催讨与债务自认记录，证明法定诉讼时效中断。",
                "【原告针对诉讼时效抗辩出示公证微信催讨记录】\n针对被告主张借款已逾期超过3年诉讼时效之抗辩，原告当庭出示经公证处电子数据保全固化的微信聊天记录：\n2024年5月15日借期届满后，李四于当日10:20通过微信明确催告张三还款，张三于11:05回复称“上游工程款这周还没回款，请求宽限一个月到6月15日前一定连本带息转清”。\n依据《中华人民共和国民法典》第195条规定，该微信记录证实出借人提出了履行请求且借款人同意履行，依法发生诉讼时效法定中断效力，诉讼时效自2024年5月15日起重新计算3年，原告于此时起诉并未超过诉讼时效，请求依法驳回被告的时效抗辩。",
            ),
        ],
    },
    MultiTurnScenario {
        title: "买卖合同 · 禁反言自相矛盾与诉求纠正",
        tag: "法理门禁 · 诉求自相矛盾纠正",
        outcome: "第1轮主张合同无效又索要违约金被禁反言门禁拦截 → 第2轮纠正为确认合同有效并出示送货签收单，顺利通过裁判。",
        steps: &[
            (
                "第 1 轮：存在法律逻辑矛盾的起诉",
                "同时主张合同无效返还货款与支付违约金，预期触发神经符号禁反言门禁拦截。",
                "原告与被告签订买卖合同，约定收货后30天内支付货款20万元，逾期按日万分之五计付违约金。原告主张双方签订的买卖合同违反强制性规定属于无效合同，请求法院确认合同无效并返还已付货款20万元；同时又主张被告违约，请求判令被告按合同约定支付违约金5万元。",
            ),
            (
                "第 2 轮：纠正诉求自相矛盾并出具送货单",
                "撤回无效主张，确认合同有效并出示盖章签收单，诉求转为支付货款与合规违约金。",
                "【原告正式纠正并变更诉讼请求】\n原告正式撤回确认合同无效之主张，明确主张双方签订的买卖合同合法有效！\n变更后诉讼请求为：1. 判令被告支付拖欠货款20万元；2. 判令被告支付逾期付款违约金（自愿调减按同期LPR标准计付）。\n【出具交付证据】原告当庭出示《物资送货签收单文本》（单号SH-2023-08019），证明原告已将40吨HRB400螺纹钢筋交付给被告，由被告项目部仓管员王强签字并加盖乙建筑公司项目部收货专用章，验收合格入库。原告已完全履行供货义务，被告迟延付款120天违约事实清楚，请法官依法支持原告变更后的诉请。",
            ),
        ],
    },
    MultiTurnScenario {
        title: "被告应诉反驳 · 出具反面凭证推翻借贷",
        tag: "抗辩反转 · 实质法律关系认定",
        outcome: "第1轮原告仅有口头借贷陈述与银行流水 → 第2轮被告出示转账附言为合伙投资款的回单，法官采信被告抗辩驳回还款诉求。",
        steps: &[
            (
                "第 1 轮：原告单方口头借贷主张",
                "原告主张双方转账20万系口头借贷，无书面借条，要求还款。",
                "原告陈强起诉被告刘伟归还借款20万元。陈强主张双方口头约定借款，自己于2023年5月10日通过网银转账20万元给刘伟用于周转，现借期已届满1年，刘伟一直拒绝还款。陈强起诉要求刘伟归还本金20万元及利息。",
            ),
            (
                "第 2 轮：被告应诉出示合伙投资反面证据",
                "被告出示银行电子回单，附言赫然由原告亲自填写为合伙投资款，彻底推翻借款合意。",
                "【被告刘伟应诉答辩并出具反面证据】\n被告刘伟当庭提交中国工商银行网上银行电子回单原件文本（单号：20230510-ICBC-99182301）：\n付款人：陈强，收款人：刘伟，转账金额：￥200,000.00元，转账时间：2023-05-10 16:10:00。\n【关键证据记载】该回单“转账用途/附言”由原告陈强亲自填写为：“共同合伙投资项目启动资金”！\n答辩意见：原告主张的民间借贷法律关系无事实依据。原告给付的20万元实为双方合作餐饮项目的合伙投资款，属于合伙合同法律关系，应按合伙清算规则处理，而非民间借贷。原告以借款为由主张还款无事实与法律依据，请求人民法院依法驳回原告全部诉讼请求。",
            ),
        ],
    },
    MultiTurnScenario {
        title: "建设工程 · 实际施工人突破相对性追索",
        tag: "建设工程 · 相对性突破与质量折价",
        outcome: "第1轮起诉挂靠追索工程款 → 第2轮出具五方竣工验收与三方结算审核书锁定发包人欠款，法官支持发包人在欠付款范围内承担直接清偿责任。",
        steps: &[
            (
                "第 1 轮：实际施工人主张总包与发包人付款",
                "王某挂靠总包承建涉案主体工程，工程已竣工交付，起诉发包人直接付款。",
                "原告实际施工人王建国挂靠某一级资质建工集团承建某商住楼主体结构工程。涉案工程已于2023年11月竣工验收合格并交付发包人使用。总承包建工集团尚欠原告工程款120万元，发包人尚欠总包建工集团工程款150万元。现王建国根据《最高人民法院关于审理建设工程施工合同纠纷案件适用法律问题的解释（一）》第四十三条规定起诉建工集团支付工程款，并请求发包人在欠付工程款范围内承担直接清偿责任。",
            ),
            (
                "第 2 轮：出具工程结算审核单与竣工备案表",
                "出示发包人、总包人与实际施工人三方结算单与五方竣工验收备案，锁定质量合格及欠付数额。",
                "【原告补充提交建设工程竣工结算审核证明】\n1. 《工程质量五方竣工验收备案表》（编号：JG-2023-W108）：证明涉案商住楼主体工程已于2023年11月20日经发包、设计、施工、监理单位联合验收合格，工程已正式交付使用。\n2. 《工程结算审核协议》：发包人海蓝置业、总承包建工集团与原告王建国三方共同签字盖章，确认涉案工程审定总结算款1850万元，建工集团欠付原告120万元，且发包人尚欠建工集团工程尾款150万元未付。\n【请求】依据民法典第七百九十三条及建工司法解释（一）第四十三条，请求判决发包人在欠付工程款150万元限额内向原告直接清偿120万元工程款。",
            ),
        ],
    },
    MultiTurnScenario {
        title: "劳动争议 · 未签合同二倍工资与违法辞退",
        tag: "劳动争议 · 事实劳动关系与双倍差额",
        outcome: "第1轮起诉未签合同双倍工资与违法辞退赔偿金 → 第2轮出具银行代发工资流水、考勤公证与辞退微信，法官依法全额支持仲裁诉求。",
        steps: &[
            (
                "第 1 轮：劳动者申请仲裁主张二倍工资与2N赔偿",
                "入职近1年未签书面合同，无故遭单方辞退，主张11个月二倍工资差额及违法解除赔偿金。",
                "申请人李某于2023年6月1日入职被申请人某科技公司从事研发工作，月薪1.5万元，公司一直未与其签订书面劳动合同。2024年4月15日，公司在未提前通知且无任何法定过错理由的情况下，直接将李某移出工作群并单方通知辞退。李某向劳动人事争议仲裁委员会申请仲裁，请求裁决公司支付2023年7月至2024年4月未签劳动合同二倍工资差额15万元，以及违法解除劳动合同赔偿金（2N）3万元，并出具离职证明。",
            ),
            (
                "第 2 轮：出具银行薪资代发明细与打卡审批公证",
                "提交银行每月代发工资流水、钉钉工作打卡与HR辞退微信，证明事实劳动关系及违法辞退事实。",
                "【申请人李某补充出示事实劳动关系与辞退凭证】\n1. 《招商银行账户交易明细清单》：2023年7月至2024年4月每月10日均收到被申请人转账汇款￥15,000.00元，转账附言统一载明为“职工月度薪资代发”。\n2. 《公证书·钉钉打卡考勤与工作任务审批流》：证实李某接受被申请人的劳动管理与考勤约束，日均打卡率达99%，持续履行研发工作职责。\n3. 《微信聊天记录与踢群截图》：HR主管王某明确告知“即日起解除劳动关系并移交权限”，未提供任何解除依据且未提前30天通知，亦未告知工会。\n证据确凿，事实清楚，请仲裁庭依法支持申请人全部仲裁请求。",
            ),
        ],
    },
    MultiTurnScenario {
        title: "交通事故 · 交强险先行赔偿与过错打折抗辩",
        tag: "侵权纠纷 · 法定交强险先行赔偿",
        outcome: "第1轮起诉索赔人身损害 → 第2轮保险公司抗辩受害人有次要过错应扣减20% → 第3轮原告援引最高院指导案例第24号，交强险限额内不分过错全额先行赔付，法官判决支持全额交强险。",
        steps: &[
            (
                "第 1 轮：原告起诉交警定责与人身损害",
                "起诉肇事司机与承保保险公司，要求全额赔偿医疗费与伤残金21.2万元。",
                "原告李某骑行电动自行车与张某驾驶的小客车发生碰撞致锁骨骨折伤残。交警大队认定张某负主责（80%），李某负次责（20%）。涉案机动车在甲财险公司投保交强险和100万元商业三者险。李某产生合规医疗费5.2万元、伤残赔偿金16万元，起诉要求甲财险公司在交强险和商业三者险限额内先行赔付，不足部分由侵权人张某承担。",
            ),
            (
                "第 2 轮：保险公司应诉抗辩（过错相抵打八折）",
                "保险公司辩称原告负次要过错，交强险与商业险理赔款均应扣减20%过错比例。",
                "【被告甲财产保险公司应诉答辩意见】\n答辩人认可涉案车辆投保了交强险及商业三者险，但依据交警出具的《道路交通事故认定书》，原告李某自身存在违法驾驶电动车行为，负事故次要责任（20%）。依据民法典第一千一百七十三条关于过错相抵之规定，受害人对同一损害的发生有过错的，应当减轻侵权人及保险公司的责任。因此，原告主张的医疗费及伤残金赔偿总额，应全额扣减20%后，保险公司方按80%比例予以赔付。",
            ),
            (
                "第 3 轮：原告援引最高院指导案例第24号抗辩反击",
                "出具医疗单据与定责书，明确援引最高法指导案例第24号：交强险法定限额内先行足额赔付，不按过错打折！",
                "【原告针对保险公司过错打折抗辩之反驳意见】\n原告出具《道路交通事故认定书》及全部合规医疗费发票原件。\n【法律适用反驳】保险公司主张交强险按过错打折的主张公然违法！依据《最高人民法院指导案例第24号：荣宝英诉王阳、永诚财险案》及《民法典》第一千二百一十三条法定赔偿顺序规则：\n1. 机动车发生交通事故，由承保交强险的保险公司在法定责任限额（医疗费限额1.8万元、伤残赔偿限额18万元）内先行予以足额赔偿，不按受害人过错比例打折！\n2. 扣除交强险全额先行赔付的19.8万元后，剩余医疗费超出部分（5.2万-1.8万=3.4万元），方可依据80%过错责任比例在商业三者险内由保险公司承担。\n请求法官依法采信最高院指导案例，刚性判令保险公司在交强险内全额先行赔付！",
            ),
        ],
    },
    MultiTurnScenario {
        title: "房屋租赁 · 提前退租押金抵扣与违约金司法酌减",
        tag: "房屋租赁 · 提前解约违约金酌减与减损义务",
        outcome: "第1轮房东起诉没收押金并主张剩余2年租金与高额违约金 → 第2轮租客出示退房交接单与房东重新挂牌出租证据，法官依民法典第585条将违约金酌减至1个月合理空置期并退还多余押金。",
        steps: &[
            (
                "第 1 轮：房东起诉主张没收押金与巨额违约金",
                "商铺租期3年月租2万，租客租满1年后提前退租，房东起诉没收4万押金并索要剩余2年租金48万与10万违约金。",
                "原告出租人李某与被告承租人陈某签订《商铺租赁合同》，约定租期3年（2022年10月至2025年9月），月租金2万元，押金4万元。陈某交清第1年租金后，于2023年10月单方通知退租并搬离。李某起诉要求：1. 依据合同约定没收全部4万元押金；2. 判令被告支付剩余2年全部租金48万元；3. 判令被告支付提前退租违约金10万元。",
            ),
            (
                "第 2 轮：租客答辩并出示房屋腾退交接单与转租证据",
                "出示双方签字房屋腾退单、水电结清发票，证明已腾退，且房东已于次月将房屋另租他人，违约金过分高于实际损失。",
                "【被告承租人陈某应诉答辩与反驳举证】\n1. 《房屋退租设施交接备忘录》：双方已于2023年10月31日现场清点验收，水电物业已全额结清，房屋装修无损，李某已收回钥匙。合同已实质解除，原告无权要求被告给付解除后剩余2年的全部租金！\n2. 《中介重新挂牌出租协议与新租客租赁合同公证书》：原告李某在收回商铺后仅空置20天，已于2023年11月20日以月租2.2万元加价转租给新租客张某，根本不存在所谓2年巨额租金损失！\n3. 【司法酌减申请】依据民法典第五百八十五条及最高人民法院城镇房屋租赁司法解释，出租人负有减损义务，原告既没收4万押金（相当于2个月租金）又主张10万违约金，过分高于造成的实际空置损失（不足1个月），请求人民法院将违约金依法酌减至1个月实际空置损失（2万元），并由已付押金冲抵后，判令原告退还多余的2万元押金！",
            ),
        ],
    },
];

fn new_legal_session_id() -> String {
    format!("legal-{}", uuid::Uuid::new_v4())
}

fn stage_index_of(status: &str) -> Option<usize> {
    if status.contains("心证") || status.contains("终审") {
        Some(4)
    } else if status.contains("门禁") {
        Some(3)
    } else if status.contains("红蓝") || status.contains("攻防") {
        Some(2)
    } else if status.contains("焦点") || status.contains("构成要件") {
        Some(1)
    } else if status.contains("事实") || status.contains("证据") {
        Some(0)
    } else {
        None
    }
}

/// 依据《诉讼费用交纳办法》第13、14条阶梯累计费率测算诉讼费与保全费
fn calc_litigation_fees(amount: f64) -> (f64, f64, f64, f64) {
    if amount <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    // 1. 案件受理费 (《诉讼费用交纳办法》第13条第1项)
    let acceptance_fee = if amount <= 10_000.0 {
        50.0
    } else if amount <= 100_000.0 {
        50.0 + (amount - 10_000.0) * 0.025
    } else if amount <= 200_000.0 {
        2_300.0 + (amount - 100_000.0) * 0.02
    } else if amount <= 500_000.0 {
        4_300.0 + (amount - 200_000.0) * 0.015
    } else if amount <= 1_000_000.0 {
        8_800.0 + (amount - 500_000.0) * 0.01
    } else if amount <= 2_000_000.0 {
        13_800.0 + (amount - 1_000_000.0) * 0.009
    } else if amount <= 5_000_000.0 {
        22_800.0 + (amount - 2_000_000.0) * 0.008
    } else if amount <= 10_000_000.0 {
        46_800.0 + (amount - 5_000_000.0) * 0.007
    } else if amount <= 20_000_000.0 {
        81_800.0 + (amount - 10_000_000.0) * 0.006
    } else {
        141_800.0 + (amount - 20_000_000.0) * 0.005
    };

    let summary_fee = acceptance_fee / 2.0;

    // 2. 财产保全申请费 (第14条第2项, 封顶5000元)
    let preservation_fee = if amount <= 1_000.0 {
        30.0
    } else if amount <= 100_000.0 {
        30.0 + (amount - 1_000.0) * 0.01
    } else {
        let f = 30.0 + 990.0 + (amount - 100_000.0) * 0.005;
        if f > 5_000.0 { 5_000.0 } else { f }
    };

    // 3. 执行申请费 (第14条第1项)
    let execution_fee = if amount <= 10_000.0 {
        50.0
    } else if amount <= 500_000.0 {
        50.0 + (amount - 10_000.0) * 0.015
    } else if amount <= 5_000_000.0 {
        7_400.0 + (amount - 500_000.0) * 0.01
    } else if amount <= 10_000_000.0 {
        52_400.0 + (amount - 5_000_000.0) * 0.005
    } else {
        77_400.0 + (amount - 10_000_000.0) * 0.001
    };

    (acceptance_fee, summary_fee, preservation_fee, execution_fee)
}

fn download_word_doc(filename: &str, title: &str, body_html: &str) {
    let html_doc = format!(
        r#"<html xmlns:o='urn:schemas-microsoft-com:office:office' xmlns:w='urn:schemas-microsoft-com:office:word' xmlns='http://www.w3.org/TR/REC-html40'>
<head>
<meta charset='utf-8'>
<title>{}</title>
<style>
body {{
    font-family: '仿宋', 'FangSong', 'SimSun', serif;
    font-size: 14pt;
    line-height: 1.8;
    margin: 40px 60px;
    color: #111;
}}
h1 {{
    font-family: '黑体', 'SimHei', sans-serif;
    font-size: 22pt;
    text-align: center;
    margin-bottom: 24px;
    color: #1a1a1a;
}}
h2 {{
    font-family: '黑体', 'SimHei', sans-serif;
    font-size: 15pt;
    margin-top: 24px;
    margin-bottom: 8px;
    color: #3b2f1e;
}}
table {{
    border-collapse: collapse;
    width: 100%;
    margin: 15px 0;
}}
th, td {{
    border: 1px solid #444;
    padding: 8px 12px;
    text-align: left;
    font-size: 11pt;
}}
th {{
    background: #f0ede5;
    font-weight: bold;
}}
.sign-box {{
    margin-top: 50px;
    text-align: right;
    line-height: 2.2;
    font-size: 14pt;
}}
</style>
</head>
<body>
<h1>{}</h1>
{}
</body>
</html>"#,
        title, title, body_html
    );

    let script = format!(
        r#"(function() {{
            const blob = new Blob([{}], {{ type: 'application/msword;charset=utf-8' }});
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = {};
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
            URL.revokeObjectURL(url);
        }})()"#,
        serde_json::to_string(&html_doc).unwrap_or_default(),
        serde_json::to_string(filename).unwrap_or_default(),
    );
    let _ = js_sys::eval(&script);
}

#[component]
pub fn LegalPage() -> impl IntoView {
    let session_id = create_rw_signal(new_legal_session_id());
    let (input_val, set_input_val) = create_signal(String::new());
    let (uploaded_file, set_uploaded_file) = create_signal(Option::<String>::None);
    let file_input_ref = create_node_ref::<leptos::html::Input>();
    let msg_id_counter = create_rw_signal(1usize);
    let (functional_mode, set_functional_mode) = create_signal("dialectic".to_string());
    let welcome = "您好，我是 **⚖️ 综合法律智能工作台**。\n\n本平台已全面升级为多场景一体化民商事法律中枢，为您提供四大专业法律服务模块：\n\n- ⚖️ **诉讼辩法推演**: 5阶段庭审逻辑（事实提取、争议焦点三段论、红蓝攻防推演、神经符号刚性门禁、终审心证）。\n- 🔍 **合同智能审查**: 逐条条款合规排雷、识别4倍LPR利息与超额违约金、单方霸王免责条款，并出具可直接替换的 **Redline** 修订文本。\n- 📝 **规范合同起草**: 依据民法典一键起草民间借条、房屋租赁合同、买卖供销合同、标准劳动合同及商事催款律师函。\n- 💬 **诉前协商咨询**: 纠纷法律关系定性、博弈筹码与成本测算、开箱即用微信/短信催告沟通模版，指导通过人民调解+法院司法确认零诉讼费赋予直接强制执行力。\n\n请在上方切换功能模式，或点击右侧 **示例** 快速体验！".to_string();
    let messages = create_rw_signal(vec![(0usize, "ai".to_string(), create_rw_signal(welcome))]);
    let (loading, set_loading) = create_signal(false);
    let (status, set_status) = create_signal(String::from("待命：请输入案情"));
    let (engine, set_engine) = create_signal(String::from("Argus-Legal-Agent"));
    let (stage, set_stage) = create_signal(None::<usize>);
    let (total_tokens, set_total_tokens) = create_signal(0usize);
    let (sidebar_tab, set_sidebar_tab) = create_signal(2usize); // 默认打开 2: 🎭 多轮演练剧本
    let (copied_key, set_copied_key) = create_signal(String::new());
    let (fee_amount, set_fee_amount) = create_signal(200_000.0f64);
    let (user_role, set_user_role) = create_signal("judge".to_string());
    let (lpr_principal, set_lpr_principal) = create_signal(100_000.0f64);
    let (lpr_agreed_rate, set_lpr_agreed_rate) = create_signal(24.0f64);
    let (lpr_benchmark, _set_lpr_benchmark) = create_signal(3.10f64);
    let (limitation_kind, set_limitation_kind) = create_signal("general".to_string());
    let (limitation_start, set_limitation_start) = create_signal("2023-05-10".to_string());

    let do_copy = move |key: String, text: &'static str| {
        let script = format!("navigator.clipboard.writeText({})", serde_json::to_string(text).unwrap_or_default());
        let _ = js_sys::eval(&script);
        set_copied_key.set(key);
        set_timeout(
            move || {
                set_copied_key.set(String::new());
            },
            std::time::Duration::from_millis(2000),
        );
    };

    let do_insert = move |text: &'static str| {
        set_input_val.set(text.to_string());
    };

    let chat_ref = create_node_ref::<leptos::html::Div>();
    let scroll_to_bottom = move || {
        if let Some(el) = chat_ref.get_untracked() {
            el.set_scroll_top(el.scroll_height());
        }
    };

    let send_message = move |text: String| {
        let text = text.trim().to_string();
        if text.is_empty() || loading.get_untracked() {
            return;
        }
        set_input_val.set(String::new());
        set_uploaded_file.set(None);
        set_loading.set(true);
        set_stage.set(Some(0));
        let mode = functional_mode.get_untracked();
        let mode_prefix = match mode.as_str() {
            "contract_review" => "【模式：合同审查】\n",
            "contract_draft" => "【模式：合同起草】\n",
            "consultation" => "【模式：诉前咨询】\n",
            _ => "【模式：诉讼推演】\n",
        };
        let start_status = match mode.as_str() {
            "contract_review" => "正在审查合同条款与排查红线...".to_string(),
            "contract_draft" => "正在依据民法典起草合同草案...".to_string(),
            "consultation" => "正在评估维权筹码与定制协商方案...".to_string(),
            _ => "正在提交案情并展开辩法推演...".to_string(),
        };
        set_status.set(start_status);

        let user_id = msg_id_counter.get_untracked();
        let ai_id = user_id + 1;
        msg_id_counter.set(ai_id + 1);
        let ai_sig = create_rw_signal(String::new());
        messages.update(|m| {
            m.push((user_id, "user".to_string(), create_rw_signal(text.clone())));
            m.push((ai_id, "ai".to_string(), ai_sig));
        });
        request_animation_frame(move || scroll_to_bottom());

        let sid = session_id.get_untracked();
        let role = user_role.get_untracked();
        let role_prefix = match role.as_str() {
            "plaintiff" => "【身份：原告律师】\n",
            "defendant" => "【身份：被告律师】\n",
            "corporate" => "【身份：企业法务】\n",
            "citizen" => "【身份：大众维权】\n",
            _ => "【身份：法官审判】\n",
        };
        let outgoing_text = if text.contains("【模式：") {
            if text.contains("【身份：") || text.contains("【角色：") {
                text.clone()
            } else {
                format!("{}{}", role_prefix, text)
            }
        } else if text.contains("【身份：") || text.contains("【角色：") {
            format!("{}{}", mode_prefix, text)
        } else {
            format!("{}{}{}", mode_prefix, role_prefix, text)
        };

        spawn_local(async move {
            use futures::StreamExt;
            match crate::api::client::post_chat_stream_with_session(
                &outgoing_text,
                Some(LEGAL_MODEL_ID.to_string()),
                &sid,
            )
            .await
            {
                Ok(mut stream) => {
                    let mut decoder = ProtocolDecoder::new();
                    while let Some(chunk) = stream.next().await {
                        match chunk {
                            Ok(chunk) => {
                                for ev in decoder.decode_chunk(&chunk) {
                                    match ev {
                                        AgentEvent::TextChunk(t) => {
                                            ai_sig.update(|s| s.push_str(&t));
                                            request_animation_frame(move || scroll_to_bottom());
                                        }
                                        AgentEvent::EngineIdent(e) => set_engine.set(e),
                                        AgentEvent::StatusUpdate(s) => {
                                            if let Some(i) = stage_index_of(&s) {
                                                set_stage.set(Some(i));
                                            }
                                            set_status.set(s);
                                        }
                                        AgentEvent::ResourceMetric { tokens, .. } => {
                                            set_total_tokens.update(|t| *t += tokens);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            Err(e) => {
                                ai_sig.update(|s| s.push_str(&format!("\n\n> [!CAUTION]\n> **网络通信中断**: {}", e)));
                            }
                        }
                    }
                    if let Some(AgentEvent::TextChunk(tail)) = decoder.flush() {
                        ai_sig.update(|s| s.push_str(&tail));
                    }
                    let cur_mode = functional_mode.get_untracked();
                    let stages_len = match cur_mode.as_str() {
                        "contract_review" | "contract_draft" | "consultation" => 4,
                        _ => STAGES.len(),
                    };
                    set_stage.set(Some(stages_len));
                    let done_status = match cur_mode.as_str() {
                        "contract_review" => "✅ 合同智能审查与红线排查完成".to_string(),
                        "contract_draft" => "✅ 规范合同草案起草完成".to_string(),
                        "consultation" => "✅ 诉前协商方案与沟通模板已就绪".to_string(),
                        _ => "✅ 本轮辩法推演完成".to_string(),
                    };
                    set_status.set(done_status);
                }
                Err(e) => {
                    ai_sig.set(format!(
                        "> [!CAUTION]\n> **无法连接法律辩法引擎**: {}\n>\n> 请确认后端已在 18883 端口启动：`python -m app.main`",
                        e
                    ));
                    set_stage.set(None);
                    set_status.set("连接失败".to_string());
                }
            }
            set_loading.set(false);
            request_animation_frame(move || scroll_to_bottom());
        });
    };

    let reset_case = move |_| {
        session_id.set(new_legal_session_id());
        messages.update(|m| m.truncate(1));
        set_stage.set(None);
        set_total_tokens.set(0);
        set_status.set("待命：请输入案情".to_string());
        set_uploaded_file.set(None);
    };

    let on_file_change = move |ev: Event| {
        if let Some(target) = ev.target() {
            if let Ok(input) = target.dyn_into::<HtmlInputElement>() {
                if let Some(files) = input.files() {
                    if let Some(file) = files.get(0) {
                        let name = file.name();
                        let size_kb = (file.size() as f64 / 1024.0).round() as u64;
                        set_uploaded_file.set(Some(format!("{} ({} KB)", name, size_kb)));
                        set_input_val.set(format!(
                            "【已补充提交核验物证】附件：《{}》（{} KB），包含出借人银行转账电子回单及双方签字借条原件，经当庭质证核验属实。",
                            name, size_kb
                        ));
                    }
                }
            }
        }
    };

    let trigger_file_select = move |_| {
        if let Some(input_el) = file_input_ref.get() {
            input_el.click();
        }
    };

    let session_short = move || {
        let s = session_id.get();
        s.chars().rev().take(8).collect::<String>().chars().rev().collect::<String>()
    };

    let export_word_doc = move |_| {
        let mut content_html = String::new();
        let msgs = messages.get_untracked();
        for (_id, sender, sig) in msgs {
            let text = sig.get_untracked();
            if text.trim().is_empty() {
                continue;
            }
            if sender == "user" {
                let escaped = text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('\n', "<br/>");
                content_html.push_str(&format!(
                    r#"<div style="margin: 18px 0; padding: 12px 16px; background: #fbf7ee; border-left: 5px solid #8a6d3b; border-radius: 4px;">
                        <div style="font-weight: bold; color: #5c4322; margin-bottom: 6px; font-size: 13pt;">【当事人陈述与举证】</div>
                        <div style="font-size: 12pt; line-height: 1.7; color: #222;">{}</div>
                    </div>"#,
                    escaped
                ));
            } else {
                let rendered = render_markdown(&text);
                content_html.push_str(&format!(
                    r#"<div style="margin: 20px 0; padding: 14px 18px; background: #ffffff; border: 1px solid #e0ded9; border-radius: 4px;">
                        <div style="font-weight: bold; color: #1f3d7a; margin-bottom: 8px; font-size: 13pt; border-bottom: 1px solid #eee; padding-bottom: 4px;">【智能合议裁判预判意见】</div>
                        <div class="markdown-body" style="font-size: 12pt; line-height: 1.8; color: #222;">{}</div>
                    </div>"#,
                    rendered
                ));
            }
        }

        let sid = session_id.get_untracked();
        let short_sid = session_short();
        let html_doc = format!(
            r#"<html xmlns:o='urn:schemas-microsoft-com:office:office' xmlns:w='urn:schemas-microsoft-com:office:word' xmlns='http://www.w3.org/TR/REC-html40'>
<head>
<meta charset='utf-8'>
<title>民商事法律辩法意见书与裁判预判报告</title>
<style>
body {{
    font-family: '仿宋', 'FangSong', 'SimSun', serif;
    font-size: 13pt;
    line-height: 1.8;
    margin: 40px 60px;
    color: #111;
}}
h1 {{
    font-family: '黑体', 'SimHei', sans-serif;
    font-size: 22pt;
    text-align: center;
    margin-bottom: 6px;
    color: #1a1a1a;
}}
.subtitle {{
    text-align: center;
    font-size: 12pt;
    color: #666;
    margin-bottom: 24px;
}}
.meta-card {{
    border: 1px solid #c8b99d;
    background: #fdfcf9;
    padding: 12px 18px;
    margin-bottom: 25px;
    font-size: 11pt;
    line-height: 1.6;
}}
table {{
    border-collapse: collapse;
    width: 100%;
    margin: 15px 0;
}}
th, td {{
    border: 1px solid #999;
    padding: 6px 10px;
    text-align: left;
    font-size: 11pt;
}}
th {{
    background: #f0ede5;
    font-weight: bold;
}}
blockquote {{
    border-left: 4px solid #8a6d3b;
    margin: 10px 0;
    padding: 6px 12px;
    background: #f9f8f4;
}}
</style>
</head>
<body>
<h1>民商事法律辩法意见书与裁判预判报告</h1>
<div class="subtitle">三段论演绎推理 · 法定构成要件核验 · 红蓝攻防推演 · 神经符号法理门禁</div>
<div class="meta-card">
    <p style="margin: 3px 0;"><b>案卷会话编号：</b> {}</p>
    <p style="margin: 3px 0;"><b>合议推演引擎：</b> Argus Legal Dialectic Agent (民商事诉讼专长版)</p>
</div>
<hr style="border: none; border-top: 2px solid #8a6d3b; margin: 20px 0;"/>
<div>{}</div>
<hr style="border: none; border-top: 1px solid #ccc; margin: 30px 0 10px 0;"/>
<div style="font-size: 10pt; color: #888; text-align: center;">
    本报告由 Argus 智能法律推理系统基于当事人主张陈述、抗辩意见及客观物证自动合议推演生成，供民商事诉讼准备与裁判推演参考。
</div>
</body>
</html>"#,
            sid,
            content_html
        );

        let filename = format!("民商事裁判意见书_{}.doc", short_sid);
        let script = format!(
            r#"(function() {{
                const blob = new Blob([{}], {{ type: 'application/msword;charset=utf-8' }});
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = {};
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
            }})()"#,
            serde_json::to_string(&html_doc).unwrap_or_default(),
            serde_json::to_string(&filename).unwrap_or_default(),
        );
        let _ = js_sys::eval(&script);
    };

    let export_complaint = move |_| {
        let (fee_acc, _, fee_pres, _) = calc_litigation_fees(fee_amount.get());
        let body = format!(
            r#"<div style="margin-bottom: 15px;">
<p><b>原告：</b>【出借人/卖方/实际施工人/劳动者姓名】，身份证号：110101XXXXXXXXXXXX，住所地：北京市朝阳区XX路XX号，联系电话：138XXXXXXXX。</p>
<p><b>被告：</b>【借款人/买方/总包方/用人单位名称】，统一社会信用代码/身份证号：911101XXXXXXXXXX，住所地：北京市海淀区XX大厦XX室，法定代表人：张三，联系电话：139XXXXXXXX。</p>
</div>

<h2>诉讼请求：</h2>
<ol style="line-height: 2.0;">
    <li>判令被告立即向原告清偿款项本金共计人民币 <b>￥{:.2}元</b>（大写：人民币贰拾万元整）；</li>
    <li>判令被告按合同约定（或按同期全国银行间同业拆借中心公布的一年期LPR标准）支付自逾期之日起至实际清偿之日止的逾期利息/违约金；</li>
    <li>判令被告承担本案全部诉讼费用（预估案件受理费 <b>￥{:.2}元</b>，财产保全申请费 <b>￥{:.2}元</b>）。</li>
</ol>

<h2>事实与理由：</h2>
<p style="text-indent: 2em;">双方于【签订日期】订立书面合同，原告已全面履行合同义务，被告无正当理由拖欠款项未付。双方债权债务关系明确，有客观书面凭证及银行往来明细相互印证。现原告多次催讨未果，依据《中华人民共和国民法典》及《中华人民共和国民事诉讼法》相关规定，特向贵院提起诉讼，望判如所请。</p>

<h2>证据清单：</h2>
<table>
    <tr><th>序号</th><th>证据名称</th><th>证据类型</th><th>证明目的</th></tr>
    <tr><td>1</td><td>书面协议 / 借据 / 合同文本原件</td><td>书证</td><td>证明双方权利义务及合意成立</td></tr>
    <tr><td>2</td><td>银行网银转账电子回单 / 发票</td><td>电子数据</td><td>证明款项交付或货物已完全履行</td></tr>
    <tr><td>3</td><td>微信催款对账记录公证书</td><td>电子数据</td><td>证明债权确定且诉讼时效法定中断</td></tr>
</table>

<p style="margin-top: 30px;">此致</p>
<p><b>北京市朝阳区人民法院</b></p>

<div class="sign-box">
    <p>具状人（签字捺印/盖章）：__________________</p>
    <p>日期：2026年 ____ 月 ____ 日</p>
</div>"#,
            fee_amount.get(),
            fee_acc,
            fee_pres
        );
        download_word_doc("民事起诉状_规范范本.doc", "民 事 起 诉 状", &body);
    };

    let export_defense = move |_| {
        let body = r#"<div style="margin-bottom: 15px;">
<p><b>答辩人（原审被告）：</b>【借款人/买受人/总包人/用人单位姓名或名称】</p>
<p><b>被答辩人（原审原告）：</b>【出借人/出卖人/实际施工人/劳动者姓名或名称】</p>
</div>

<p style="text-indent: 2em; margin-top: 15px;">答辩人因被答辩人起诉民商事合同纠纷一案，现依法提出答辩意见如下：</p>

<h2>答辩请求：</h2>
<p style="font-weight: bold; line-height: 2.0;">依法裁定驳回被答辩人对答辩人的全部诉讼请求，并判令被答辩人承担本案全部诉讼费用。</p>

<h2>事实与理由：</h2>
<ol style="line-height: 2.0;">
    <li><b>基础法律关系不成立：</b>双方往来款项系合伙投资款或往来货款抵扣，并不具备民间借贷之真实合意，被答辩人以借款为由主张权利缺乏事实依据；</li>
    <li><b>诉讼时效已届满：</b>被答辩人主张的债权已超过法定三年普通诉讼时效期间，且不存在法定诉讼时效中断事由，答辩人依法享有诉讼时效抗辩权；</li>
    <li><b>违约金及利息过高：</b>被答辩人主张的利息及违约金严重超过合同成立时一年期LPR四倍法定保护上限，超出部分依法不受司法保护。</li>
</ol>

<p style="margin-top: 30px;">此致</p>
<p><b>北京市朝阳区人民法院</b></p>

<div class="sign-box">
    <p>答辩人（签字捺印/盖章）：__________________</p>
    <p>日期：2026年 ____ 月 ____ 日</p>
</div>"#;
        download_word_doc("民事答辩状_规范范本.doc", "民 事 答 辩 状", body);
    };

    let export_evidence_catalog = move |_| {
        let body = r#"<p><b>案由：</b>民商事诉讼纠纷   <b>提交方：</b>原告方 / 被告方</p>
<table>
    <tr>
        <th style="width: 8%;">序号</th>
        <th style="width: 25%;">证据名称</th>
        <th style="width: 12%;">证据形式</th>
        <th style="width: 8%;">页数</th>
        <th style="width: 32%;">证明目的</th>
        <th style="width: 15%;">原件核验情况</th>
    </tr>
    <tr>
        <td>1</td>
        <td>《借款协议》及借据原件</td>
        <td>书证原件</td>
        <td>2页</td>
        <td>证明双方民间借贷合意成立，借款金额大写贰拾万元整，约定年利率12%</td>
        <td>已当庭出示原件供核对</td>
    </tr>
    <tr>
        <td>2</td>
        <td>银行网上银行转账电子回单</td>
        <td>电子数据</td>
        <td>1页</td>
        <td>证明出借人款项已全额交付至借款人账户，附言注明借款交付，实践合同生效</td>
        <td>电子回单经银行网银验真</td>
    </tr>
    <tr>
        <td>3</td>
        <td>公证微信催款对账聊天记录</td>
        <td>电子数据公证</td>
        <td>4页</td>
        <td>证明出借人到期主张权利，借款人自认债务并请求宽限，发生法定诉讼时效中断</td>
        <td>经公证书原本在卷佐证</td>
    </tr>
    <tr>
        <td>4</td>
        <td>物资送货验收签收单</td>
        <td>书证原件</td>
        <td>1页</td>
        <td>证明供货方已完全履行交付义务，项目部经办人签名盖章确认验收合格入库</td>
        <td>持有签字盖章原件</td>
    </tr>
</table>

<h2>质证三性指引原则：</h2>
<ol style="line-height: 1.8;">
    <li><b>真实性：</b>审查载体是否客观存在，印章签名是否伪造，电子数据是否被篡改或截断；</li>
    <li><b>合法性：</b>审查取证途径是否侵害他人合法权益或违反法律强制性规定；</li>
    <li><b>关联性：</b>审查证据与待证案件事实（权利发生、变更或消灭）之间是否存在因果联系。</li>
</ol>

<div class="sign-box">
    <p>举证人（签名盖章）：__________________</p>
    <p>日期：2026年 ____ 月 ____ 日</p>
</div>"#;
        download_word_doc("证据目录与质证意见书_范本.doc", "民事诉讼证据目录与质证意见书", body);
    };

    view! {
        <div class="page-container" style="background: #f5f3ee; padding: 24px; height: 100%; display: flex; flex-direction: column; box-sizing: border-box; overflow: hidden;">
            // ---------- 头部 ----------
            <header style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 14px;">
                <div>
                    <h2 style="font-size: 24px; font-weight: 700; color: #3b2f1e; margin: 0; display: flex; align-items: center; gap: 12px;">
                        {move || match functional_mode.get().as_str() {
                            "contract_review" => "🔍 合同智能审查工作台",
                            "contract_draft" => "📝 规范合同起草工作台",
                            "consultation" => "💬 诉前协商与调解顾问",
                            _ => "⚖️ 法律辩法智能体",
                        }}
                        <span style="font-size: 12px; font-weight: 500; color: #8a6d3b; background: #f3e8d2; padding: 2px 10px; border-radius: 10px;">
                            {move || match functional_mode.get().as_str() {
                                "contract_review" => "条款排雷 · 4倍LPR与管辖陷阱 · Redline修订",
                                "contract_draft" => "民法典合规 · 借条/租赁/买卖/劳动/律师函",
                                "consultation" => "博弈筹码评估 · 微信取证模板 · 司法确认",
                                _ => "民商事诉讼 · 三段论 · 红蓝对抗",
                            }}
                        </span>
                    </h2>
                    <div style="font-size: 12px; color: #8c8c8c; margin-top: 6px; font-family: monospace;">
                        "CASE_SESSION: ..." {session_short}
                    </div>
                </div>
                <div style="display: flex; gap: 10px; align-items: center;">
                    <div style="font-size: 13px; color: #389e0d; background: #f6ffed; border: 1px solid #b7eb8f; padding: 4px 12px; border-radius: 16px;">
                        "引擎: " {move || engine.get()}
                    </div>
                    <div style="font-size: 13px; color: #8a6d3b; background: #fffbe6; border: 1px solid #ffe58f; padding: 4px 12px; border-radius: 16px; max-width: 360px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">
                        {move || status.get()}
                    </div>
                    <div style="font-size: 13px; color: #595959; background: #fff; border: 1px solid #d9d9d9; padding: 4px 12px; border-radius: 16px;">
                        "Tokens: " {move || total_tokens.get()}
                    </div>
                    <button
                        type="button"
                        on:click=export_word_doc
                        style="background: #ffffff; color: #8a6d3b; border: 1px solid #8a6d3b; padding: 6px 14px; border-radius: 6px; font-weight: 600; cursor: pointer; display: flex; align-items: center; gap: 4px;"
                        title="将当前文书或裁判意见书导出为 Word 规范文档 (.doc)"
                    >"📥 导出文书 (Word)"</button>
                    <button
                        type="button"
                        on:click=reset_case
                        style="background: #8a6d3b; color: #fff; border: none; padding: 6px 14px; border-radius: 6px; font-weight: 600; cursor: pointer;"
                    >"＋ 新事务"</button>
                </div>
            </header>

            // ---------- 🏛️ 核心业务功能模式切换栏 (4大场景) ----------
            <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 10px; padding: 8px 14px; margin-bottom: 10px; display: flex; align-items: center; justify-content: space-between; box-shadow: 0 1px 4px rgba(0,0,0,0.03);">
                <div style="display: flex; align-items: center; gap: 8px;">
                    <span style="font-size: 13px; font-weight: 700; color: #3b2f1e; white-space: nowrap;">
                        "🏛️ 核心功能模式："
                    </span>
                    <div style="display: flex; background: #f5f3ee; border-radius: 8px; padding: 3px; gap: 6px;">
                        {FUNCTIONAL_MODES.iter().map(|(m_key, m_name, m_desc, m_color)| {
                            let key = *m_key;
                            let name = *m_name;
                            let desc = *m_desc;
                            let color = *m_color;
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        set_functional_mode.set(key.to_string());
                                        set_stage.set(None);
                                    }
                                    style=move || {
                                        let active = functional_mode.get() == key;
                                        let bg = if active { "#ffffff" } else { "transparent" };
                                        let text_color = if active { color } else { "#595959" };
                                        let font_w = if active { "700" } else { "500" };
                                        let border = if active { format!("1px solid {color}") } else { "1px solid transparent".to_string() };
                                        let shadow = if active { "0 2px 5px rgba(0,0,0,0.08)" } else { "none" };
                                        format!("border: {border}; background: {bg}; color: {text_color}; font-weight: {font_w}; font-size: 13px; padding: 6px 14px; border-radius: 6px; cursor: pointer; box-shadow: {shadow}; transition: all .2s; white-space: nowrap;")
                                    }
                                    title=desc
                                >
                                    {name}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div style="font-size: 12px; color: #595959; background: #fafafa; border: 1px solid #f0f0f0; padding: 4px 12px; border-radius: 6px;">
                    {move || {
                        let cur = functional_mode.get();
                        let found = FUNCTIONAL_MODES.iter().find(|(k, _, _, _)| *k == cur);
                        found.map(|(_, _, d, _)| *d).unwrap_or("民商事全流程法律工作台")
                    }}
                </div>
            </div>

            // ---------- 推演流水线 (动态自适应当前模式) ----------
            <div style="display: flex; gap: 8px; margin-bottom: 12px;">
                {move || {
                    let cur_mode = functional_mode.get();
                    let cur_stages: Vec<(&'static str, &'static str)> = match cur_mode.as_str() {
                        "contract_review" => vec![
                            ("📋", "要素诊断"),
                            ("🚨", "红线排查"),
                            ("✏️", "Redline方案"),
                            ("🛡️", "风控留痕"),
                        ],
                        "contract_draft" => vec![
                            ("🎯", "交易要件"),
                            ("📑", "条款生成"),
                            ("⚖️", "违约管辖"),
                            ("💡", "签约指南"),
                        ],
                        "consultation" => vec![
                            ("📊", "关系定性"),
                            ("♟️", "阶梯博弈"),
                            ("📱", "沟通模板"),
                            ("📝", "司法确认"),
                        ],
                        _ => STAGES.to_vec(),
                    };
                    cur_stages.into_iter().enumerate().map(|(i, (icon, label))| {
                        view! {
                            <div style=move || {
                                let (bg, color, border) = match stage.get() {
                                    Some(cur) if i < cur => ("#f6ffed", "#389e0d", "#b7eb8f"),
                                    Some(cur) if i == cur => ("#fff7e6", "#d46b08", "#ffc069"),
                                    _ => ("#ffffff", "#8c8c8c", "#e8e8e8"),
                                };
                                format!("flex: 1; text-align: center; padding: 8px 6px; border-radius: 8px; font-size: 13px; font-weight: 600; background: {bg}; color: {color}; border: 1px solid {border}; transition: all .3s;")
                            }>
                                {icon} " " {label}
                                {move || match stage.get() {
                                    Some(cur) if i < cur => " ✓",
                                    Some(cur) if i == cur => " …",
                                    _ => "",
                                }}
                            </div>
                        }
                    }).collect_view()
                }}
            </div>

            // ---------- 业务人群角色身份切换栏 ----------
            <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 10px; padding: 8px 14px; margin-bottom: 14px; display: flex; align-items: center; justify-content: space-between; box-shadow: 0 1px 4px rgba(0,0,0,0.03);">
                <div style="display: flex; align-items: center; gap: 8px;">
                    <span style="font-size: 12px; font-weight: 700; color: #595959; white-space: nowrap;">
                        "🎭 业务角色视角："
                    </span>
                    <div style="display: flex; background: #f5f3ee; border-radius: 8px; padding: 2px; gap: 4px;">
                        {USER_ROLES.iter().map(|(r_key, r_name, r_desc, r_color)| {
                            let key = *r_key;
                            let name = *r_name;
                            let desc = *r_desc;
                            let color = *r_color;
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| set_user_role.set(key.to_string())
                                    style=move || {
                                        let active = user_role.get() == key;
                                        let bg = if active { "#ffffff" } else { "transparent" };
                                        let text_color = if active { color } else { "#595959" };
                                        let font_w = if active { "700" } else { "500" };
                                        let shadow = if active { "0 1px 3px rgba(0,0,0,0.1)" } else { "none" };
                                        format!("border: none; background: {bg}; color: {text_color}; font-weight: {font_w}; font-size: 12px; padding: 5px 12px; border-radius: 6px; cursor: pointer; box-shadow: {shadow}; transition: all .2s; white-space: nowrap;")
                                    }
                                    title=desc
                                >
                                    {name}
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>

                <div style="font-size: 12px; color: #8a6d3b; background: #fffbe6; border: 1px solid #ffe58f; padding: 3px 12px; border-radius: 6px; display: flex; align-items: center; gap: 4px;">
                    {move || {
                        let cur = user_role.get();
                        let found = USER_ROLES.iter().find(|(k, _, _, _)| *k == cur);
                        let desc = found.map(|(_, _, d, _)| *d).unwrap_or("中立裁判 · 要件核验");
                        format!("当前视角输出导向：{}", desc)
                    }}
                </div>
            </div>

            // ---------- 主体 ----------
            <div style="flex: 1; min-height: 0; display: flex; gap: 16px;">
                // 对话区
                <div style="flex: 1; min-width: 0; display: flex; flex-direction: column; background: #fff; border-radius: 12px; box-shadow: 0 2px 12px rgba(0,0,0,0.06); overflow: hidden;">
                    <div node_ref=chat_ref style="flex: 1; overflow-y: auto; padding: 20px;">
                        <For
                            each=move || messages.get()
                            key=|m| m.0
                            children=move |(_id, sender, content_sig)| {
                                let is_ai = sender == "ai";
                                let html = create_memo(move |_| {
                                    crate::utils::sanitize::sanitize_html(&render_markdown(&content_sig.get()))
                                });
                                let wrap_style = if is_ai {
                                    "display: flex; justify-content: flex-start; margin-bottom: 16px;"
                                } else {
                                    "display: flex; justify-content: flex-end; margin-bottom: 16px;"
                                };
                                let bubble_style = if is_ai {
                                    "max-width: 88%; background: #fbfaf7; border: 1px solid #ede4d3; border-left: 4px solid #8a6d3b; border-radius: 8px; padding: 12px 16px; color: #262626;"
                                } else {
                                    "max-width: 75%; background: #8a6d3b; color: #fff; border-radius: 12px 12px 2px 12px; padding: 10px 14px; white-space: pre-wrap;"
                                };
                                view! {
                                    <div style=wrap_style>
                                        <div style=bubble_style>
                                            <div class="chat-content markdown-content" inner_html=move || html.get()></div>
                                        </div>
                                    </div>
                                }
                            }
                        />
                        {move || loading.get().then(|| view! {
                            <div style="color: #8a6d3b; font-size: 13px; padding: 4px 8px;">"⚖️ 合议推演中，请稍候..."</div>
                        })}
                    </div>

                    <form
                        style="display: flex; flex-direction: column; gap: 10px; padding: 14px; border-top: 1px solid #f0f0f0; background: #fafafa;"
                        on:submit=move |ev| {
                            ev.prevent_default();
                            send_message(input_val.get_untracked());
                        }
                    >
                        // ---------- 证据交互与快捷操作工具栏 (动态自适应当前模式) ----------
                        <div style="display: flex; gap: 8px; align-items: center; flex-wrap: wrap;">
                            {move || {
                                match functional_mode.get().as_str() {
                                    "contract_review" => view! {
                                        <div style="display: flex; gap: 6px; align-items: center; flex-wrap: wrap;">
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(REVIEW_SAMPLE_CASES[0].1)
                                                disabled=move || loading.get()
                                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #0958d9; cursor: pointer;"
                                                title="一键填入36%高息与超额违约金借款合同样本"
                                            >
                                                "🔍 36%高息借款条款"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(REVIEW_SAMPLE_CASES[1].1)
                                                disabled=move || loading.get()
                                                style="background: #fff1f0; border: 1px solid #ffa39e; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #cf1322; cursor: pointer;"
                                                title="一键填入商铺租赁霸王免责与押金没收条款样本"
                                            >
                                                "🚨 租赁单方霸王条款"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(REVIEW_SAMPLE_CASES[2].1)
                                                disabled=move || loading.get()
                                                style="background: #fff7e6; border: 1px solid #ffd591; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                                title="一键填入买卖合同异议期缺失与管辖陷阱样本"
                                            >
                                                "⚠️ 买卖异议与管辖陷阱"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(REVIEW_SAMPLE_CASES[3].1)
                                                disabled=move || loading.get()
                                                style="background: #f9f0ff; border: 1px solid #d3adf7; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #722ed1; cursor: pointer;"
                                                title="一键填入建工背靠背付款霸王条款样本"
                                            >
                                                "🏗️ 建工背靠背条款"
                                            </button>
                                        </div>
                                    }.into_view(),
                                    "contract_draft" => view! {
                                        <div style="display: flex; gap: 6px; align-items: center; flex-wrap: wrap;">
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(DRAFT_SAMPLE_CASES[0].1)
                                                disabled=move || loading.get()
                                                style="background: #f6ffed; border: 1px solid #b7eb8f; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #389e0d; cursor: pointer;"
                                                title="一键填入4倍LPR合规借据起草需求"
                                            >
                                                "📝 规范借据协议需求"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(DRAFT_SAMPLE_CASES[1].1)
                                                disabled=move || loading.get()
                                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #0958d9; cursor: pointer;"
                                                title="一键填入房屋租赁合规范本起草需求"
                                            >
                                                "🏠 房屋租赁合规范本"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(DRAFT_SAMPLE_CASES[2].1)
                                                disabled=move || loading.get()
                                                style="background: #fff7e6; border: 1px solid #ffd591; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                                title="一键填入工业品买卖供销合同起草需求"
                                            >
                                                "📦 买卖供销采购合同"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(DRAFT_SAMPLE_CASES[3].1)
                                                disabled=move || loading.get()
                                                style="background: #fff1f0; border: 1px solid #ffa39e; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #cf1322; cursor: pointer;"
                                                title="一键填入正式商事催收告知律师函需求"
                                            >
                                                "⚖️ 商事催款律师函"
                                            </button>
                                        </div>
                                    }.into_view(),
                                    "consultation" => view! {
                                        <div style="display: flex; gap: 6px; align-items: center; flex-wrap: wrap;">
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(CONSULTATION_SAMPLE_CASES[0].1)
                                                disabled=move || loading.get()
                                                style="background: #f9f0ff; border: 1px solid #d3adf7; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #722ed1; cursor: pointer;"
                                                title="一键填入借款到期拖欠微信取证与协商咨询"
                                            >
                                                "💬 借款催收微信取证"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(CONSULTATION_SAMPLE_CASES[1].1)
                                                disabled=move || loading.get()
                                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #0958d9; cursor: pointer;"
                                                title="一键填入未签合同违法辞退谈判咨询"
                                            >
                                                "💼 违法辞退索赔谈判"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(CONSULTATION_SAMPLE_CASES[2].1)
                                                disabled=move || loading.get()
                                                style="background: #fff7e6; border: 1px solid #ffd591; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                                title="一键填入房东扣押金交涉话术模板"
                                            >
                                                "🏠 房东扣押金交涉话术"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(CONSULTATION_SAMPLE_CASES[3].1)
                                                disabled=move || loading.get()
                                                style="background: #f6ffed; border: 1px solid #b7eb8f; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #389e0d; cursor: pointer;"
                                                title="一键填入商事买方拖欠货款阶梯施压与司法确认咨询"
                                            >
                                                "🤝 诉前和解+司法确认"
                                            </button>
                                        </div>
                                    }.into_view(),
                                    _ => view! {
                                        <div style="display: flex; gap: 6px; align-items: center; flex-wrap: wrap;">
                                            <input
                                                type="file"
                                                node_ref=file_input_ref
                                                accept="image/*,.pdf,.doc,.docx"
                                                style="display: none;"
                                                on:change=on_file_change
                                            />
                                            <button
                                                type="button"
                                                on:click=trigger_file_select
                                                disabled=move || loading.get()
                                                style="display: flex; align-items: center; gap: 4px; background: #ffffff; border: 1px solid #d9d9d9; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #3b2f1e; cursor: pointer;"
                                                title="从本地选取证据借条、转账单照片或PDF文件进行补充质证"
                                            >
                                                "📎 本地附件"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(EVIDENCE_REPOSITORY[0].3)
                                                disabled=move || loading.get()
                                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #1890ff; cursor: pointer;"
                                            >
                                                "📜 填入《借条原件》"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(EVIDENCE_REPOSITORY[1].3)
                                                disabled=move || loading.get()
                                                style="background: #e6f7ff; border: 1px solid #91d5ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #1890ff; cursor: pointer;"
                                            >
                                                "🏦 填入《银行回单》"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(EVIDENCE_REPOSITORY[2].3)
                                                disabled=move || loading.get()
                                                style="background: #f6ffed; border: 1px solid #b7eb8f; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #389e0d; cursor: pointer;"
                                            >
                                                "📑 完整证据链"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(EVIDENCE_REPOSITORY[8].3)
                                                disabled=move || loading.get()
                                                style="background: #fff7e6; border: 1px solid #ffd591; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                            >
                                                "🚗 填入《事故认定》"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| do_insert(EVIDENCE_REPOSITORY[9].3)
                                                disabled=move || loading.get()
                                                style="background: #f0f5ff; border: 1px solid #adc6ff; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #1d39c4; cursor: pointer;"
                                            >
                                                "🏠 填入《退租交接》"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| set_sidebar_tab.set(1)
                                                style="background: #fffbe6; border: 1px solid #ffe58f; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #d46b08; cursor: pointer;"
                                            >
                                                "🗄️ 证据库 →"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| set_sidebar_tab.set(2)
                                                style="background: #f9f0ff; border: 1px solid #d3adf7; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #722ed1; cursor: pointer;"
                                            >
                                                "🎭 剧本 →"
                                            </button>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    send_message("跳过，无补充证据".to_string());
                                                }
                                                disabled=move || loading.get()
                                                style="background: #f5f5f5; border: 1px solid #d9d9d9; padding: 5px 10px; border-radius: 6px; font-size: 12px; font-weight: 500; color: #8c8c8c; cursor: pointer;"
                                            >
                                                "⏭️ 跳过"
                                            </button>
                                        </div>
                                    }.into_view(),
                                }
                            }}
                            {move || uploaded_file.get().map(|f| view! {
                                <span style="font-size: 12px; color: #389e0d; background: #f6ffed; border: 1px solid #b7eb8f; padding: 3px 10px; border-radius: 4px; display: inline-flex; align-items: center; gap: 4px;">
                                    "✅ 已加载凭证: " {f}
                                </span>
                            })}
                        </div>

                        // ---------- 输入框与提交按钮 ----------
                        <div style="display: flex; gap: 10px;">
                            <textarea
                                rows="3"
                                placeholder=move || match functional_mode.get().as_str() {
                                    "contract_review" => "粘贴待审查的合同文本或具体条款（例如：借款协议中约定月息3%违约金按日1%，且押金一概不退...）",
                                    "contract_draft" => "描述您需要起草的合同或法律文书要求（例如：起草一份借款协议，出借20万元，期限1年，利息合规...）",
                                    "consultation" => "描述您遇到的纠纷困境与目前掌握的材料（例如：朋友欠我10万元快3年了一直拖延，微信不回，该怎么通过谈判和合法手段要回...）",
                                    _ => "请出具具体的证据文本（如借条原件条款、银行电子回单明细、微信催讨记录等）或点击上方凭证模板调取...",
                                }
                                style="flex: 1; resize: none; border: 1px solid #d9d9d9; border-radius: 8px; padding: 10px; font-size: 14px; font-family: inherit;"
                                prop:value=input_val
                                on:input=move |e| set_input_val.set(event_target_value(&e))
                            ></textarea>
                            <button
                                type="submit"
                                disabled=move || loading.get()
                                style="width: 110px; background: #8a6d3b; color: #fff; border: none; border-radius: 8px; font-weight: 600; cursor: pointer;"
                            >
                                {move || if loading.get() {
                                    "推演中..."
                                } else {
                                    match functional_mode.get().as_str() {
                                        "contract_review" => "开始审查",
                                        "contract_draft" => "起草草案",
                                        "consultation" => "生成方案",
                                        _ => "提交辩法",
                                    }
                                }}
                            </button>
                        </div>
                    </form>
                </div>

                // 侧栏 (宽度 350px，支持选项卡切换 案情 / 证据仓库 / 多轮剧本)
                <aside style="width: 350px; flex-shrink: 0; display: flex; flex-direction: column; gap: 14px; overflow-y: auto;">
                    // ---------- 选项卡切换 ----------
                    <div style="background: #fff; border-radius: 12px; padding: 16px; box-shadow: 0 2px 12px rgba(0,0,0,0.06);">
                        <div style="display: flex; background: #f0ece1; border-radius: 8px; padding: 3px; gap: 4px; margin-bottom: 14px;">
                            <button
                                type="button"
                                on:click=move |_| set_sidebar_tab.set(0)
                                style=move || {
                                    let active = sidebar_tab.get() == 0;
                                    let bg = if active { "#ffffff" } else { "transparent" };
                                    let color = if active { "#3b2f1e" } else { "#8a6d3b" };
                                    let shadow = if active { "0 1px 4px rgba(0,0,0,0.08)" } else { "none" };
                                    format!("flex: 1; padding: 6px 0; border: none; border-radius: 6px; background: {bg}; color: {color}; font-weight: 700; font-size: 11px; cursor: pointer; box-shadow: {shadow}; transition: all .2s;")
                                }
                            >"📂 示例"</button>
                            <button
                                type="button"
                                on:click=move |_| set_sidebar_tab.set(1)
                                style=move || {
                                    let active = sidebar_tab.get() == 1;
                                    let bg = if active { "#ffffff" } else { "transparent" };
                                    let color = if active { "#3b2f1e" } else { "#8a6d3b" };
                                    let shadow = if active { "0 1px 4px rgba(0,0,0,0.08)" } else { "none" };
                                    format!("flex: 1; padding: 6px 0; border: none; border-radius: 6px; background: {bg}; color: {color}; font-weight: 700; font-size: 11px; cursor: pointer; box-shadow: {shadow}; transition: all .2s;")
                                }
                            >"🗄️ 凭证"</button>
                            <button
                                type="button"
                                on:click=move |_| set_sidebar_tab.set(2)
                                style=move || {
                                    let active = sidebar_tab.get() == 2;
                                    let bg = if active { "#ffffff" } else { "transparent" };
                                    let color = if active { "#722ed1" } else { "#8a6d3b" };
                                    let shadow = if active { "0 1px 4px rgba(0,0,0,0.08)" } else { "none" };
                                    format!("flex: 1; padding: 6px 0; border: none; border-radius: 6px; background: {bg}; color: {color}; font-weight: 700; font-size: 11px; cursor: pointer; box-shadow: {shadow}; transition: all .2s;")
                                }
                            >"🎭 剧本"</button>
                            <button
                                type="button"
                                on:click=move |_| set_sidebar_tab.set(3)
                                style=move || {
                                    let active = sidebar_tab.get() == 3;
                                    let bg = if active { "#ffffff" } else { "transparent" };
                                    let color = if active { "#0958d9" } else { "#8a6d3b" };
                                    let shadow = if active { "0 1px 4px rgba(0,0,0,0.08)" } else { "none" };
                                    format!("flex: 1; padding: 6px 0; border: none; border-radius: 6px; background: {bg}; color: {color}; font-weight: 700; font-size: 11px; cursor: pointer; box-shadow: {shadow}; transition: all .2s;")
                                }
                            >"🛠️ 工具"</button>
                        </div>

                        // TAB 0: 示例案情/范本
                        {move || (sidebar_tab.get() == 0).then(|| {
                            let cur_mode = functional_mode.get();
                            let cases: &[(&str, &str)] = match cur_mode.as_str() {
                                "contract_review" => &REVIEW_SAMPLE_CASES,
                                "contract_draft" => &DRAFT_SAMPLE_CASES,
                                "consultation" => &CONSULTATION_SAMPLE_CASES,
                                _ => &SAMPLE_CASES,
                            };
                            let tip = match cur_mode.as_str() {
                                "contract_review" => "点击下方典型高危合同条款，一键发起智能合规审查与Redline排雷：",
                                "contract_draft" => "点击下方规范需求，一键起草民商事合同与正式催款律师函：",
                                "consultation" => "点击下方典型纠纷困境，一键生成诉前博弈策略与沟通话术模板：",
                                _ => "点击下方案情可快速发起民商事诉讼起诉主张：",
                            };
                            view! {
                                <div>
                                    <div style="font-size: 12px; color: #8c8c8c; margin-bottom: 10px;">{tip}</div>
                                    {cases.iter().map(|(title, body)| {
                                        let title = *title;
                                        let body = *body;
                                        view! {
                                            <div
                                                on:click=move |_| send_message(body.to_string())
                                                style="cursor: pointer; border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 10px; margin-bottom: 8px; transition: all .2s;"
                                            >
                                                <div style="font-size: 13px; font-weight: 600; color: #8a6d3b; margin-bottom: 4px;">{title}</div>
                                                <div style="font-size: 12px; color: #595959; line-height: 1.5; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden;">{body}</div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }
                        })}

                        // TAB 1: 证据凭证仓库 (可复制 / 填入测试)
                        {move || (sidebar_tab.get() == 1).then(|| view! {
                            <div>
                                <div style="font-size: 12px; color: #8a6d3b; background: #fffbe6; border: 1px solid #ffe58f; border-radius: 6px; padding: 8px 10px; margin-bottom: 12px; line-height: 1.5;">
                                    "💡 真实法律票据与凭证文本库：用于替代图片上传进行免成本大模型测试，支持一键填入或复制。"
                                </div>
                                {EVIDENCE_REPOSITORY.iter().enumerate().map(|(idx, (title, tag, desc, text))| {
                                    let title = *title;
                                    let tag = *tag;
                                    let desc = *desc;
                                    let text = *text;
                                    let key = format!("ev-{}", idx);
                                    let key_c = key.clone();
                                    let is_copied = move || copied_key.get() == key_c;
                                    view! {
                                        <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 10px; margin-bottom: 10px;">
                                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px;">
                                                <div style="font-size: 13px; font-weight: 700; color: #3b2f1e;">{title}</div>
                                                <span style="font-size: 11px; color: #8a6d3b; background: #f3e8d2; padding: 2px 6px; border-radius: 4px; white-space: nowrap;">{tag}</span>
                                            </div>
                                            <div style="font-size: 11px; color: #595959; line-height: 1.4; margin-bottom: 8px;">
                                                {desc}
                                            </div>
                                            <div style="display: flex; gap: 6px; justify-content: flex-end;">
                                                <button
                                                    type="button"
                                                    on:click=move |_| do_copy(key.clone(), text)
                                                    style="background: #ffffff; border: 1px solid #d9d9d9; padding: 4px 8px; border-radius: 4px; font-size: 11px; color: #595959; cursor: pointer;"
                                                >
                                                    {move || if is_copied() { "✅ 已复制" } else { "📋 复制文本" }}
                                                </button>
                                                <button
                                                    type="button"
                                                    on:click=move |_| do_insert(text)
                                                    style="background: #8a6d3b; border: none; padding: 4px 10px; border-radius: 4px; font-size: 11px; font-weight: 600; color: #ffffff; cursor: pointer;"
                                                >
                                                    "📥 填入输入框"
                                                </button>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        })}

                        // TAB 2: 多轮演练剧本 (结构化多轮攻防质证脚本，分步骤一键填入与复制)
                        {move || (sidebar_tab.get() == 2).then(|| view! {
                            <div>
                                <div style="font-size: 12px; color: #722ed1; background: #f9f0ff; border: 1px solid #d3adf7; border-radius: 6px; padding: 8px 10px; margin-bottom: 12px; line-height: 1.5;">
                                    "🎬 典型多轮攻防质证脚本：按轮次点击【📥 填入第X轮】或【📋 复制】，完整演练证据突袭、诉求纠正与心证裁决。"
                                </div>
                                {MULTI_TURN_SCENARIOS.iter().enumerate().map(|(s_idx, scenario)| {
                                    let title = scenario.title;
                                    let tag = scenario.tag;
                                    let outcome = scenario.outcome;
                                    let steps = scenario.steps;
                                    view! {
                                        <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 10px; margin-bottom: 12px;">
                                            <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px;">
                                                <div style="font-size: 13px; font-weight: 700; color: #3b2f1e;">{title}</div>
                                                <span style="font-size: 11px; color: #722ed1; background: #f9f0ff; border: 1px solid #d3adf7; padding: 2px 6px; border-radius: 4px; white-space: nowrap;">{tag}</span>
                                            </div>
                                            <div style="font-size: 11px; color: #8a6d3b; background: #fffbe6; padding: 4px 8px; border-radius: 4px; line-height: 1.4; margin-bottom: 8px;">
                                                "【预期走向】" {outcome}
                                            </div>

                                            <div style="display: flex; flex-direction: column; gap: 8px;">
                                                {steps.iter().enumerate().map(|(step_idx, (step_title, step_desc, step_text))| {
                                                    let step_title = *step_title;
                                                    let step_desc = *step_desc;
                                                    let step_text = *step_text;
                                                    let key = format!("sc-{}-{}", s_idx, step_idx);
                                                    let key_c = key.clone();
                                                    let is_copied = move || copied_key.get() == key_c;
                                                    let round_num = step_idx + 1;
                                                    view! {
                                                        <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 6px; padding: 8px 10px;">
                                                            <div style="font-size: 12px; font-weight: 600; color: #262626; margin-bottom: 2px;">
                                                                {step_title}
                                                            </div>
                                                            <div style="font-size: 11px; color: #8c8c8c; margin-bottom: 6px;">
                                                                {step_desc}
                                                            </div>
                                                            <div style="display: flex; gap: 6px; justify-content: flex-end;">
                                                                <button
                                                                    type="button"
                                                                    on:click=move |_| do_copy(key.clone(), step_text)
                                                                    style="background: #fafafa; border: 1px solid #d9d9d9; padding: 3px 8px; border-radius: 4px; font-size: 11px; color: #595959; cursor: pointer;"
                                                                >
                                                                    {move || if is_copied() { "✅ 已复制" } else { "📋 复制" }}
                                                                </button>
                                                                <button
                                                                    type="button"
                                                                    on:click=move |_| do_insert(step_text)
                                                                    style="background: #722ed1; border: none; padding: 3px 10px; border-radius: 4px; font-size: 11px; font-weight: 600; color: #ffffff; cursor: pointer;"
                                                                >
                                                                    "📥 填入第" {round_num} "轮"
                                                                </button>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        })}

                        // TAB 3: 🛠️ 诉讼工具箱 (诉讼费/保全费试算与文书一键生成)
                        {move || (sidebar_tab.get() == 3).then(|| {
                            let (fee_acc, fee_sum, fee_pres, fee_exec) = calc_litigation_fees(fee_amount.get());
                            view! {
                                <div>
                                    <div style="font-size: 12px; color: #0958d9; background: #e6f4ff; border: 1px solid #91caff; border-radius: 6px; padding: 8px 10px; margin-bottom: 12px; line-height: 1.5;">
                                        "🛠️ 诉讼实战工具箱：诉讼费与财产保全费智能测算，以及符合最高院司法规范的诉讼文书一键导出。"
                                    </div>

                                    // ---------- 诉讼费/保全费试算卡片 ----------
                                    <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 12px; margin-bottom: 14px;">
                                        <div style="font-size: 13px; font-weight: 700; color: #3b2f1e; margin-bottom: 8px; display: flex; align-items: center; justify-content: space-between;">
                                            <span>"💰 诉讼与保全费用测算"</span>
                                            <span style="font-size: 11px; color: #8a6d3b; background: #fffbe6; padding: 2px 6px; border-radius: 4px;">"《诉费办法》第13/14条"</span>
                                        </div>

                                        <div style="margin-bottom: 8px;">
                                            <label style="font-size: 11px; color: #595959; display: block; margin-bottom: 4px;">"涉案争议标的金额 (元)："</label>
                                            <input
                                                type="number"
                                                step="10000"
                                                min="0"
                                                prop:value=move || fee_amount.get()
                                                on:input=move |e| {
                                                    if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                                        set_fee_amount.set(v);
                                                    }
                                                }
                                                style="width: 100%; box-sizing: border-box; padding: 6px 10px; border: 1px solid #d9d9d9; border-radius: 6px; font-size: 13px; font-weight: 600; color: #262626;"
                                            />
                                        </div>

                                        // 快捷预设按钮
                                        <div style="display: flex; gap: 4px; margin-bottom: 10px;">
                                            {[50_000.0, 200_000.0, 500_000.0, 1_000_000.0, 5_000_000.0].iter().map(|&amt| {
                                                let label = format!("{}万", (amt / 10000.0) as u64);
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| set_fee_amount.set(amt)
                                                        style="flex: 1; padding: 2px 0; background: #fff; border: 1px solid #d9d9d9; border-radius: 4px; font-size: 10px; color: #595959; cursor: pointer;"
                                                    >
                                                        {label}
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>

                                        // 费用结果展示面板
                                        <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 6px; padding: 8px 10px; font-size: 12px; line-height: 1.8;">
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding-bottom: 4px;">
                                                <span style="color: #595959;">"案件受理费 (普通程序):"</span>
                                                <b style="color: #cf1322;">"￥" {format!("{:.2}", fee_acc)} "元"</b>
                                            </div>
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 4px 0;">
                                                <span style="color: #595959;">"简易程序/调解 (减半):"</span>
                                                <b style="color: #389e0d;">"￥" {format!("{:.2}", fee_sum)} "元"</b>
                                            </div>
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 4px 0;">
                                                <span style="color: #595959;">"财产保全申请费:"</span>
                                                <b style="color: #0958d9;">"￥" {format!("{:.2}", fee_pres)} "元"</b>
                                            </div>
                                            <div style="display: flex; justify-content: space-between; padding-top: 4px;">
                                                <span style="color: #595959;">"执行申请费 (执行时收):"</span>
                                                <b style="color: #8c8c8c;">"￥" {format!("{:.2}", fee_exec)} "元"</b>
                                            </div>
                                        </div>
                                    </div>

                                    // ---------- 4倍 LPR 与利息合规测算卡片 ----------
                                    <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 12px; margin-bottom: 14px;">
                                        <div style="font-size: 13px; font-weight: 700; color: #3b2f1e; margin-bottom: 8px; display: flex; align-items: center; justify-content: space-between;">
                                            <span>"📈 4倍 LPR 与借贷利息测算"</span>
                                            <span style="font-size: 11px; color: #8a6d3b; background: #fffbe6; padding: 2px 6px; border-radius: 4px;">"民间借贷规定第25条"</span>
                                        </div>

                                        <div style="display: flex; gap: 8px; margin-bottom: 8px;">
                                            <div style="flex: 1;">
                                                <label style="font-size: 11px; color: #595959; display: block; margin-bottom: 2px;">"借款本金 (元):"</label>
                                                <input
                                                    type="number"
                                                    step="10000"
                                                    min="0"
                                                    prop:value=move || lpr_principal.get()
                                                    on:input=move |e| {
                                                        if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                                            set_lpr_principal.set(v);
                                                        }
                                                    }
                                                    style="width: 100%; box-sizing: border-box; padding: 4px 6px; border: 1px solid #d9d9d9; border-radius: 4px; font-size: 12px; font-weight: 600;"
                                                />
                                            </div>
                                            <div style="width: 100px;">
                                                <label style="font-size: 11px; color: #595959; display: block; margin-bottom: 2px;">"约定年利率 (%):"</label>
                                                <input
                                                    type="number"
                                                    step="1"
                                                    min="0"
                                                    prop:value=move || lpr_agreed_rate.get()
                                                    on:input=move |e| {
                                                        if let Ok(v) = event_target_value(&e).parse::<f64>() {
                                                            set_lpr_agreed_rate.set(v);
                                                        }
                                                    }
                                                    style="width: 100%; box-sizing: border-box; padding: 4px 6px; border: 1px solid #d9d9d9; border-radius: 4px; font-size: 12px; font-weight: 600;"
                                                />
                                            </div>
                                        </div>

                                        // 利率测算结果
                                        {move || {
                                            let p = lpr_principal.get();
                                            let agreed = lpr_agreed_rate.get();
                                            let bench = lpr_benchmark.get();
                                            let ceiling_rate = bench * 4.0;
                                            let legal_max_interest = p * (ceiling_rate / 100.0);
                                            let agreed_interest = p * (agreed / 100.0);
                                            let is_usury = agreed > ceiling_rate;
                                            let excess_interest = if is_usury { agreed_interest - legal_max_interest } else { 0.0 };

                                            view! {
                                                <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 6px; padding: 8px 10px; font-size: 11px; line-height: 1.7;">
                                                    <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding-bottom: 3px;">
                                                        <span style="color: #595959;">"1年期LPR基准 (最新):"</span>
                                                        <b style="color: #595959;">{format!("{:.2}%", bench)}</b>
                                                    </div>
                                                    <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 3px 0;">
                                                        <span style="color: #595959;">"法定4倍LPR保护上限:"</span>
                                                        <b style="color: #389e0d;">{format!("{:.2}% (年息￥{:.2}元)", ceiling_rate, legal_max_interest)}</b>
                                                    </div>
                                                    <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 3px 0;">
                                                        <span style="color: #595959;">"约定年利息总额:"</span>
                                                        <b style="color: #cf1322;">"￥" {format!("{:.2}", agreed_interest)} "元 (" {format!("{:.2}%", agreed)} ")"</b>
                                                    </div>
                                                    <div style="margin-top: 4px; padding: 4px 6px; border-radius: 4px; font-weight: 600;"
                                                        style:background=if is_usury { "#fff1f0" } else { "#f6ffed" }
                                                        style:color=if is_usury { "#cf1322" } else { "#389e0d" }
                                                        style:border=if is_usury { "1px solid #ffa39e" } else { "1px solid #b7eb8f" }
                                                    >
                                                        {if is_usury {
                                                            format!("⚠️ 超过法定上限！超出年息 ￥{:.2} 元属于违法高利，法院一律判决不予支持；借款人有权要求折抵借款本金。", excess_interest)
                                                        } else {
                                                            "✅ 利率在法定4倍LPR保护范围内，人民法院予以全额支持！".to_string()
                                                        }}
                                                    </div>
                                                </div>
                                            }
                                        }}
                                    </div>

                                    // ---------- 交通事故交强险限额速查 ----------
                                    <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 12px; margin-bottom: 14px;">
                                        <div style="font-size: 13px; font-weight: 700; color: #3b2f1e; margin-bottom: 6px; display: flex; align-items: center; justify-content: space-between;">
                                            <span>"🚗 交通事故交强险赔偿限额"</span>
                                            <span style="font-size: 11px; color: #0958d9; background: #e6f4ff; padding: 2px 6px; border-radius: 4px;">"指导案例24号"</span>
                                        </div>
                                        <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 6px; padding: 6px 10px; font-size: 11px; line-height: 1.6;">
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding-bottom: 2px;">
                                                <span style="color: #595959;">"死亡伤残赔偿限额:"</span>
                                                <b>"有责 180,000 元 | 无责 18,000 元"</b>
                                            </div>
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 2px 0;">
                                                <span style="color: #595959;">"医疗费用赔偿限额:"</span>
                                                <b>"有责 18,000 元 | 无责 1,800 元"</b>
                                            </div>
                                            <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding: 2px 0;">
                                                <span style="color: #595959;">"财产损失赔偿限额:"</span>
                                                <b>"有责 2,000 元 | 无责 100 元"</b>
                                            </div>
                                            <div style="color: #8a6d3b; font-size: 10px; margin-top: 3px;">
                                                "⚖️ 规则：交强险限额内先行足额全额赔偿，不扣减受害人过错比例！"
                                            </div>
                                        </div>
                                    </div>

                                    // ---------- 诉讼时效与法定除斥期间推算卡片 ----------
                                    <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 12px; margin-bottom: 14px;">
                                        <div style="font-size: 13px; font-weight: 700; color: #3b2f1e; margin-bottom: 8px; display: flex; align-items: center; justify-content: space-between;">
                                            <span>"⏳ 诉讼时效与除斥期间推算"</span>
                                            <span style="font-size: 11px; color: #722ed1; background: #f9f0ff; padding: 2px 6px; border-radius: 4px;">"期间起算与中断"</span>
                                        </div>

                                        <div style="display: flex; flex-direction: column; gap: 6px; margin-bottom: 8px;">
                                            <div>
                                                <label style="font-size: 11px; color: #595959; display: block; margin-bottom: 2px;">"期间类型 (法定义务与除斥):"</label>
                                                <select
                                                    style="width: 100%; box-sizing: border-box; padding: 4px 6px; border: 1px solid #d9d9d9; border-radius: 4px; font-size: 12px; font-weight: 500;"
                                                    on:change=move |e| set_limitation_kind.set(event_target_value(&e))
                                                    prop:value=move || limitation_kind.get()
                                                >
                                                    <option value="general">"普通民商事诉讼时效 (3年 · 可中断)"</option>
                                                    <option value="labor">"劳动争议仲裁时效 (1年 · 可中断)"</option>
                                                    <option value="lease_objection">"房屋转租异议期 (6个月 · 除斥期间不可中断)"</option>
                                                    <option value="construction_priority">"建工工程款优先受偿权 (18个月 · 除斥期间)"</option>
                                                    <option value="appeal_civil">"一审民事判决上诉期 (15日 · 程序期间)"</option>
                                                </select>
                                            </div>
                                            <div>
                                                <label style="font-size: 11px; color: #595959; display: block; margin-bottom: 2px;">"起算基准日期 (届满日/解约日/送达日):"</label>
                                                <input
                                                    type="date"
                                                    style="width: 100%; box-sizing: border-box; padding: 4px 6px; border: 1px solid #d9d9d9; border-radius: 4px; font-size: 12px;"
                                                    prop:value=move || limitation_start.get()
                                                    on:input=move |e| set_limitation_start.set(event_target_value(&e))
                                                />
                                            </div>
                                        </div>

                                        // 测算结果展示
                                        {move || {
                                            let kind = limitation_kind.get();
                                            let s_date = limitation_start.get();
                                            let parts: Vec<&str> = s_date.split('-').collect();
                                            let (expiry_str, law_tip, is_peremptory) = if parts.len() == 3 {
                                                let y = parts[0].parse::<i32>().unwrap_or(2023);
                                                let m = parts[1].parse::<i32>().unwrap_or(5);
                                                let d = parts[2].parse::<i32>().unwrap_or(10);
                                                match kind.as_str() {
                                                    "labor" => (
                                                        format!("{:04}-{:02}-{:02}", y + 1, m, d),
                                                        "《劳动争议调解仲裁法》第27条 · 劳动仲裁时效1年，可因提出协商或催告中断重新起算",
                                                        false,
                                                    ),
                                                    "lease_objection" => {
                                                        let (nm, ny) = if m + 6 > 12 { (m + 6 - 12, y + 1) } else { (m + 6, y) };
                                                        (
                                                            format!("{:04}-{:02}-{:02}", ny, nm, d),
                                                            "《民法典》第716条第2款 · 6个月转租异议期属于法定除斥期间，不可中断，逾期视为同意转租",
                                                            true,
                                                        )
                                                    }
                                                    "construction_priority" => {
                                                        let (nm, ny) = if m + 6 > 12 { (m + 6 - 12, y + 2) } else { (m + 6, y + 1) };
                                                        (
                                                            format!("{:04}-{:02}-{:02}", ny, nm, d),
                                                            "建工司法解释(一)第41条 · 优先受偿权18个月为法定除斥期间，不可中断，逾期权利自始消灭",
                                                            true,
                                                        )
                                                    }
                                                    "appeal_civil" => (
                                                        format!("{:04}-{:02}-{:02}", y, m, if d + 15 > 30 { 30 } else { d + 15 }),
                                                        "《民事诉讼法》第171条 · 判决书送达后15日内须向上级法院递交上诉状，逾期判决生效",
                                                        true,
                                                    ),
                                                    _ => (
                                                        format!("{:04}-{:02}-{:02}", y + 3, m, d),
                                                        "《民法典》第188/195条 · 普通诉讼时效3年，可通过书面催告函或微信对账发生法定中断重新计算",
                                                        false,
                                                    ),
                                                }
                                            } else {
                                                ("待输入合法日期".to_string(), "请选择或输入 YYYY-MM-DD", false)
                                            };

                                            view! {
                                                <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 6px; padding: 8px 10px; font-size: 11px; line-height: 1.6;">
                                                    <div style="display: flex; justify-content: space-between; border-bottom: 1px dashed #f0f0f0; padding-bottom: 3px;">
                                                        <span style="color: #595959;">"法定届满截止日:"</span>
                                                        <b style="color: #cf1322; font-size: 12px;">{expiry_str}</b>
                                                    </div>
                                                    <div style="margin-top: 4px; padding: 4px 6px; border-radius: 4px; font-size: 10px; line-height: 1.5;"
                                                        style:background=if is_peremptory { "#fffbe6" } else { "#f0f5ff" }
                                                        style:color=if is_peremptory { "#d46b08" } else { "#1d39c4" }
                                                        style:border=if is_peremptory { "1px solid #ffe58f" } else { "1px solid #adc6ff" }
                                                    >
                                                        {if is_peremptory { "⚠️ [法定不变除斥期间] " } else { "💡 [可中断诉讼时效] " }}
                                                        {law_tip}
                                                    </div>
                                                </div>
                                            }
                                        }}
                                    </div>

                                    // ---------- 诉讼文书一键导出 ----------
                                    <div style="border: 1px solid #ede4d3; background: #fbfaf7; border-radius: 8px; padding: 12px; margin-bottom: 14px;">
                                        <div style="font-size: 13px; font-weight: 700; color: #3b2f1e; margin-bottom: 6px;">
                                            "📑 诉讼文书规范一键套打"
                                        </div>
                                        <div style="font-size: 11px; color: #8c8c8c; margin-bottom: 10px;">
                                            "自动带入标的额与法庭证据要件，直接下载规范 Word 文档 (.doc)："
                                        </div>

                                        <div style="display: flex; flex-direction: column; gap: 8px;">
                                            <button
                                                type="button"
                                                on:click=export_complaint
                                                style="display: flex; justify-content: space-between; align-items: center; background: #ffffff; border: 1px solid #b7eb8f; padding: 8px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #389e0d; cursor: pointer;"
                                            >
                                                <span>"📥 导出《民事起诉状》(规范范本)"</span>
                                                <span style="font-size: 11px; font-weight: normal; color: #8c8c8c;">".doc 格式"</span>
                                            </button>

                                            <button
                                                type="button"
                                                on:click=export_defense
                                                style="display: flex; justify-content: space-between; align-items: center; background: #ffffff; border: 1px solid #ffa39e; padding: 8px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #cf1322; cursor: pointer;"
                                            >
                                                <span>"📥 导出《民事答辩状》(规范范本)"</span>
                                                <span style="font-size: 11px; font-weight: normal; color: #8c8c8c;">".doc 格式"</span>
                                            </button>

                                            <button
                                                type="button"
                                                on:click=export_evidence_catalog
                                                style="display: flex; justify-content: space-between; align-items: center; background: #ffffff; border: 1px solid #91caff; padding: 8px 10px; border-radius: 6px; font-size: 12px; font-weight: 600; color: #0958d9; cursor: pointer;"
                                            >
                                                <span>"📥 导出《证据目录及质证意见书》"</span>
                                                <span style="font-size: 11px; font-weight: normal; color: #8c8c8c;">".doc 格式"</span>
                                            </button>
                                        </div>
                                    </div>

                                    // ---------- 立案管辖权法定指引 ----------
                                    <div style="background: #ffffff; border: 1px solid #e8e8e8; border-radius: 8px; padding: 10px 12px; font-size: 11px; color: #595959; line-height: 1.6;">
                                        <div style="font-weight: 700; color: #3b2f1e; margin-bottom: 4px;">"🏛️ 法定管辖法院速查指引"</div>
                                        <div>"• <b>合同纠纷：</b>被告住所地或合同履行地基层法院（民诉法第24条）"</div>
                                        <div>"• <b>建设工程：</b>不动产所在地法院专属管辖（民诉法解释第28条）"</div>
                                        <div>"• <b>劳动争议：</b>用人单位住所地/劳动合同履行地仲裁委先行仲裁"</div>
                                    </div>
                                </div>
                            }
                        })}
                    </div>

                    <div style="background: #fff; border-radius: 12px; padding: 16px; box-shadow: 0 2px 12px rgba(0,0,0,0.06); font-size: 12px; color: #595959; line-height: 1.7;">
                        <div style="font-weight: 700; color: #3b2f1e; margin-bottom: 8px; font-size: 14px;">"🛡️ 神经符号门禁"</div>
                        <div>"• 诉讼时效：3年，催告/起诉中断重算（民法典第188、195条）"</div>
                        <div>"• 利息上限：合同成立时一年期 LPR 的 4 倍，超出部分不予支持"</div>
                        <div>"• 实践合同：自然人借贷须有款项交付凭证（民法典第679条）"</div>
                        <div>"• 禁反言：主张合同无效同时主张违约金属自相矛盾"</div>
                    </div>

                    <div style="background: #fffbe6; border: 1px solid #ffe58f; border-radius: 12px; padding: 12px; font-size: 12px; color: #8a6d3b; line-height: 1.6;">
                        "⚠️ 本工具输出为辅助性法律分析，不构成正式法律意见，重大诉讼请咨询执业律师。"
                    </div>
                </aside>
            </div>
        </div>
    }
}
