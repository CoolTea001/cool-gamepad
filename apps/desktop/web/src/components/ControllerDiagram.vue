<script setup lang="ts">
import { computed } from 'vue'
import { BIT, faceLabel } from '@/lib/labels'
import type { FaceStyle, Pad } from '@/types/protocol'

const props = defineProps<{
  pad: Pad
  style: FaceStyle
  connected: boolean
  /** Name of the attached controller, e.g. "Xbox Series X Controller". */
  device?: string | null
  /** When true every button, trigger and stick is a click target. */
  interactive?: boolean
}>()

const emit = defineEmits<{
  button: [bit: number, down: boolean]
  trigger: [which: 'lt' | 'rt', value: number]
  stick: [which: 'left' | 'right', x: number, y: number]
}>()

const lt = computed(() => Number(props.pad.lt) || 0)
const rt = computed(() => Number(props.pad.rt) || 0)
const ltOpacity = computed(() => (0.06 + (lt.value / 255) * 0.78).toFixed(3))
const rtOpacity = computed(() => (0.06 + (rt.value / 255) * 0.78).toFixed(3))
const ltOn = computed(() => props.connected && lt.value > 24)
const rtOn = computed(() => props.connected && rt.value > 24)
const statusLabel = computed(() => (props.connected ? props.device?.trim() || '手柄' : '未连接手柄'))

/**
 * Controller artwork. Paths are traced from the reference Xbox Series
 * controller drawing and share the 1744 × 1136 artwork coordinate space.
 */
const PAD_ART = {
  body: 'M245.5,1080.4C188.0,1071.6 153.1,1027.2 138.6,944.5C120.1,838.2 161.2,651.1 260.3,390.0C283.8,328.3 296.4,297.1 301.4,288.6C306.6,279.9 317.0,269.4 328.0,262.0C343.2,251.7 344.6,249.8 351.4,229.2C359.2,205.8 366.9,199.0 407.5,179.1C460.6,153.1 531.6,134.0 574.9,134.0C591.8,134.0 601.3,137.2 623.1,150.1C647.4,164.4 655.1,167.0 678.0,169.0C696.1,170.6 1021.2,169.8 1029.5,168.1C1041.5,165.7 1051.0,161.8 1069.1,151.5C1097.2,135.5 1100.4,134.5 1122.5,134.6C1157.4,134.7 1213.5,147.1 1251.5,163.0C1257.0,165.3 1263.2,167.8 1265.3,168.6C1271.6,170.9 1312.2,191.5 1319.2,195.9C1331.8,203.8 1339.3,214.2 1344.0,230.0C1349.4,248.5 1352.9,253.1 1368.7,263.3C1388.0,275.6 1394.0,285.3 1413.0,334.5C1416.2,342.8 1421.8,357.1 1425.5,366.5C1478.7,501.3 1525.1,651.3 1544.5,751.0C1550.2,780.3 1550.8,783.7 1552.9,797.5C1564.4,872.6 1563.1,926.3 1548.4,978.8C1525.0,1062.1 1462.9,1099.3 1391.5,1072.5C1370.2,1064.5 1357.9,1055.5 1328.8,1026.6C1315.9,1013.9 1294.6,992.9 1281.5,980.0C1268.3,967.1 1244.7,943.9 1229.0,928.5C1193.7,893.6 1183.9,886.1 1157.5,873.4C1134.0,862.1 1116.5,856.8 1088.1,852.3C1075.3,850.3 628.3,850.0 610.7,852.0C583.7,855.1 555.1,863.9 531.2,876.6C507.4,889.3 499.0,895.9 465.5,928.9C450.1,944.1 430.5,963.3 422.0,971.6C413.5,979.8 392.6,1000.4 375.5,1017.2C340.1,1052.1 340.2,1052.0 329.5,1058.9C315.3,1068.2 297.7,1075.5 282.6,1078.6C275.4,1080.0 250.9,1081.2 245.5,1080.4Z',
  triggerLeft: 'M413.0,151.1C413.0,126.1 412.7,126.4 443.7,122.6C472.1,119.1 473.3,119.7 472.8,135.6L472.5,144.4L450.9,152.6C439.0,157.1 425.6,162.3 421.1,164.3L413.0,167.8L413.0,151.1Z',
  triggerRight: 'M1268.5,161.9C1261.9,159.1 1248.9,154.0 1239.5,150.5C1220.3,143.3 1220.6,143.7 1221.5,132.5C1222.5,120.1 1224.7,119.4 1252.2,122.6C1282.3,126.1 1282.0,125.8 1282.0,151.0C1282.0,159.8 1281.7,167.0 1281.2,166.9C1280.8,166.9 1275.1,164.6 1268.5,161.9Z',
  shoulderLeft: 'M331.6,261.6C331.9,260.8 334.4,258.3 337.1,256.0C344.0,250.2 346.3,246.3 350.6,233.5C359.5,206.4 365.1,201.0 402.6,182.2C454.3,156.3 511.8,139.5 563.9,134.9C587.2,132.9 597.5,135.7 624.2,151.4C638.1,159.6 650.5,165.3 657.0,166.6C658.6,167.0 660.0,167.4 660.0,167.7C660.0,168.1 653.4,180.2 648.0,189.5C618.5,241.2 621.7,236.5 618.2,232.4C616.7,230.8 611.8,225.1 607.3,219.9C590.8,200.9 577.0,192.8 556.5,189.9C540.0,187.6 507.4,194.4 457.8,210.6C415.3,224.5 384.7,237.0 342.6,257.7C330.4,263.7 330.9,263.5 331.6,261.6Z',
  shoulderRight: 'M1344.0,253.6C1290.4,227.0 1237.1,207.8 1178.0,193.8C1135.5,183.8 1114.3,190.1 1087.0,221.0C1075.1,234.4 1073.1,236.5 1072.6,236.0C1072.4,235.7 1069.7,231.2 1066.7,226.0C1052.0,200.1 1049.1,195.1 1046.6,190.5C1045.0,187.8 1041.5,181.8 1038.8,177.2C1033.2,167.9 1033.1,168.1 1041.5,165.6C1048.7,163.4 1054.8,160.4 1069.6,151.7C1096.3,136.1 1106.6,133.3 1131.0,135.1C1147.9,136.3 1184.6,142.2 1191.0,144.7C1191.8,145.0 1193.2,145.4 1194.0,145.5C1211.5,147.9 1252.7,163.0 1286.0,179.2C1331.0,201.0 1334.7,204.6 1344.9,234.1C1349.9,248.6 1351.6,251.5 1358.0,256.4C1361.8,259.3 1364.9,263.6 1362.8,262.9C1362.6,262.9 1354.2,258.7 1344.0,253.6Z',
  shellTop: 'M731.2,339.5C721.6,337.7 711.5,333.8 704.3,329.1C695.6,323.3 695.5,323.3 640.5,258.2C633.3,249.7 627.4,242.3 627.2,241.6C627.0,240.9 628.5,237.7 630.3,234.4C635.8,224.9 646.7,205.7 656.6,188.0C661.7,178.9 666.3,170.9 666.7,170.1C667.4,169.0 670.1,169.0 682.5,170.0C698.5,171.2 1014.5,170.9 1022.5,169.6L1026.5,168.9L1033.9,182.2C1038.0,189.5 1046.7,205.2 1053.3,217.0C1069.1,245.5 1068.0,242.0 1063.4,247.7C1061.3,250.3 1059.3,252.7 1059.0,253.0C1058.7,253.3 1051.3,262.1 1042.5,272.5C994.5,329.7 992.1,331.9 970.4,338.1L962.5,340.4L850.5,340.6C759.9,340.8 737.1,340.6 731.2,339.5Z',
  guide: 'M836.8,324.0C815.6,320.7 795.8,304.2 788.9,284.3C781.5,262.6 787.5,235.3 802.7,221.9C808.3,217.1 815.9,219.1 828.2,228.7C835.1,234.2 835.5,235.1 832.3,238.1C816.3,253.0 802.4,278.2 801.4,294.3L800.9,302.5L804.7,295.5C809.7,286.4 813.9,280.3 821.3,271.7C828.3,263.7 844.9,247.0 846.0,247.0C849.7,247.0 881.6,284.4 887.3,295.4C890.3,301.1 890.5,301.3 890.8,298.6C892.4,285.4 882.4,265.2 863.7,243.8L856.0,235.1L860.8,231.1C866.3,226.4 880.1,219.0 883.5,219.0C886.8,219.0 895.2,228.6 899.5,237.4C920.8,280.5 883.9,331.4 836.8,324.0Z M844.0,221.9C839.1,217.8 827.0,212.5 820.8,211.7C815.9,211.1 816.8,210.3 825.7,207.5C841.8,202.2 859.5,203.0 874.5,209.6C878.2,211.3 878.3,211.4 876.0,211.8C869.5,212.7 861.9,215.6 855.4,219.6C847.2,224.6 847.3,224.6 844.0,221.9Z',
  stickRingLeft: 'M458.0,509.5C418.0,500.5 389.7,466.2 389.5,426.5C389.5,402.0 396.9,383.3 413.4,366.1C441.5,337.0 483.5,331.2 518.0,351.6C559.9,376.3 572.8,433.0 545.7,473.0C538.2,484.1 524.3,496.3 512.5,502.2C497.2,509.9 473.8,513.1 458.0,509.5Z M470.6,505.2C470.7,504.6 470.8,502.2 470.9,500.0L471.0,496.0L475.9,496.0L480.8,496.0L481.5,501.6C482.0,506.0 482.5,507.0 483.7,506.6C484.5,506.3 485.7,506.0 486.4,506.0C487.4,506.0 487.5,504.9 486.8,500.9C486.3,498.1 486.0,495.6 486.2,495.4C487.1,494.5 493.5,494.6 493.5,495.5C493.8,499.7 495.3,504.0 496.5,504.0C498.6,504.0 501.0,502.9 501.0,501.8C501.0,501.3 500.6,501.1 500.1,501.4C499.6,501.8 499.4,501.1 499.7,500.0C500.1,498.4 499.9,498.1 498.4,498.6C497.0,499.0 496.9,498.9 497.9,498.2C498.9,497.5 499.0,496.8 498.1,495.2C497.1,493.3 497.3,492.9 500.0,491.5C503.7,489.6 504.2,489.8 506.5,495.0C508.4,499.1 509.4,499.7 512.0,498.0C513.3,497.2 513.2,496.5 511.2,492.8C508.4,487.4 508.4,487.4 511.7,485.7C514.3,484.3 514.5,484.4 517.3,488.6C520.1,492.8 520.2,492.9 522.6,491.4C525.1,489.7 525.1,489.4 521.3,484.3L518.9,481.1L520.9,479.1C523.6,476.4 523.3,476.4 527.3,480.6L530.7,484.2L532.7,482.0L534.8,479.8L531.2,476.5C527.7,473.4 527.6,473.1 528.9,470.6C530.7,467.4 531.3,467.4 535.4,470.5C537.2,471.9 539.2,473.0 539.8,473.0C541.2,473.0 543.6,468.7 542.4,468.3C539.7,467.4 535.0,463.9 535.0,462.8C535.0,462.1 535.7,460.6 536.5,459.6C537.9,457.7 538.0,457.7 542.4,460.1C547.2,462.6 547.4,462.6 548.4,459.3C549.0,457.4 548.4,456.8 544.5,455.1C539.4,452.9 539.6,453.1 541.2,449.5C542.1,447.6 542.9,447.0 544.4,447.3C553.5,449.4 553.0,449.4 553.0,446.6C553.0,444.4 552.4,443.9 548.5,442.9C544.2,441.8 544.0,441.6 544.0,438.2L544.0,434.7L548.0,435.3C550.9,435.7 551.8,435.5 551.3,434.7C550.9,434.0 551.4,434.1 552.4,434.9C553.9,436.2 554.3,436.2 555.1,434.9C557.1,431.7 554.5,430.0 547.4,430.0C545.3,430.0 545.0,429.5 545.0,426.5C545.0,423.1 545.2,423.0 548.8,422.8C550.8,422.8 553.2,422.7 554.0,422.6C554.9,422.5 555.6,421.3 555.8,419.7L556.1,417.0L550.7,417.6C545.6,418.2 545.3,418.1 544.7,415.9C543.7,412.3 543.9,411.0 545.2,411.0C548.2,411.0 554.0,408.8 554.0,407.7C553.9,404.5 552.4,403.9 547.6,405.1C542.3,406.4 542.2,406.4 541.4,402.4C540.9,399.7 541.2,399.4 545.5,397.6C548.7,396.3 550.0,395.3 549.6,394.3C549.3,393.5 549.0,392.4 549.0,391.9C549.0,390.5 547.3,390.8 542.8,393.0C540.5,394.1 538.6,394.9 538.5,394.7C537.7,393.8 536.0,390.0 536.0,389.2C536.0,388.8 537.8,387.4 540.0,386.1C544.4,383.6 544.6,383.3 542.6,380.7C541.2,378.9 541.0,379.0 537.0,381.5C533.0,384.0 532.7,384.1 530.9,382.4C528.3,380.1 528.4,379.5 532.7,375.6C536.4,372.2 536.5,372.2 534.6,370.1C533.5,368.9 532.4,368.3 532.1,368.7C531.7,369.2 530.0,370.8 528.3,372.4C525.1,375.3 525.0,375.3 523.0,373.5C520.3,371.1 520.5,370.2 524.2,366.3L527.3,363.1L524.9,361.1C522.3,358.9 521.8,359.1 517.9,365.0C516.4,367.3 516.1,367.4 513.6,366.1C510.4,364.3 510.4,363.9 513.5,359.1L515.9,355.2L513.5,353.6C510.3,351.5 510.5,351.4 508.5,356.6C506.9,360.8 506.5,361.1 504.1,360.5C500.1,359.5 499.8,358.6 501.6,354.1C503.3,349.7 502.9,348.4 499.5,347.8C497.9,347.6 497.3,348.3 496.4,352.0C495.3,356.3 495.1,356.5 491.9,356.2C487.7,355.9 488.0,356.3 489.2,350.7C490.3,345.2 490.4,345.5 486.8,344.6C484.2,344.0 484.1,344.1 483.8,349.2L483.5,354.5L480.0,354.5L476.5,354.5L476.2,349.2C475.9,344.4 475.7,344.0 473.4,344.0C471.1,344.0 471.0,344.3 471.0,349.5L471.0,355.0L467.6,355.0C464.3,355.0 464.2,354.9 463.5,350.0C462.9,345.5 462.6,345.0 460.3,345.0C457.8,345.0 457.7,345.1 458.4,351.0C459.1,356.9 459.1,357.0 456.5,357.0C455.1,357.0 453.7,357.1 453.3,357.2C453.0,357.4 452.0,355.4 451.1,352.9C450.0,349.7 449.0,348.4 448.0,348.7C447.2,349.0 446.0,349.3 445.3,349.5C444.5,349.8 444.7,351.3 446.0,354.9L447.9,359.9L445.0,361.4L442.0,362.9L439.5,357.9C437.0,353.1 436.9,353.0 434.6,354.5L432.2,356.1L434.8,360.7L437.3,365.3L434.9,367.1L432.5,369.0L428.8,364.8C425.2,360.7 425.1,360.6 423.1,362.4C421.1,364.2 421.1,364.3 424.6,368.4L428.1,372.5L425.6,374.7L423.1,376.9L419.6,373.4C415.7,369.5 414.5,369.2 413.0,372.0C412.1,373.6 412.4,374.3 414.1,375.7C419.7,380.3 420.0,381.1 418.2,383.6C416.6,385.8 414.0,386.8 414.0,385.2C414.0,383.9 407.3,380.7 406.1,381.4C403.8,382.8 405.1,385.7 409.0,387.9C413.6,390.4 413.4,390.1 411.8,393.5C410.5,396.3 410.0,396.3 403.9,393.7C400.4,392.1 400.3,392.1 399.2,394.5C397.9,397.3 398.7,398.2 404.2,399.9C408.3,401.3 408.5,401.6 407.1,405.4C406.1,407.8 406.0,407.8 401.1,406.5C396.2,405.2 396.2,405.2 395.5,407.7C394.8,410.8 394.5,410.6 400.0,411.7C404.3,412.5 404.5,412.7 404.5,416.0L404.5,419.5L399.2,419.2L394.0,418.9L394.0,421.9C394.0,425.0 394.0,425.0 399.4,425.0L404.8,425.0L404.6,428.2C404.5,431.1 404.1,431.5 401.5,431.8C395.2,432.4 394.0,432.9 394.0,435.5C394.0,438.3 396.0,438.7 401.7,437.1C404.7,436.2 404.8,436.3 405.5,439.7C406.2,443.8 405.5,444.6 399.9,445.5C396.7,446.1 396.4,446.4 396.8,448.6C397.3,451.3 397.9,451.4 403.4,449.9C407.4,448.8 408.4,449.2 409.4,452.5C409.9,454.2 409.2,455.0 405.5,456.8C400.6,459.2 400.3,459.7 402.3,462.4C403.6,464.2 403.8,464.1 407.8,462.1C410.1,461.0 412.3,460.0 412.8,460.0C413.6,460.0 416.4,465.0 415.8,465.5C415.6,465.6 413.9,466.7 412.0,468.0C410.1,469.3 408.3,470.5 408.1,470.6C407.9,470.8 408.5,472.1 409.4,473.5L411.1,476.1L415.4,472.5L419.7,469.0L421.4,471.4C423.5,474.7 423.6,474.3 419.5,478.2L415.9,481.6L418.4,483.7C420.8,485.8 422.9,485.2 421.4,482.8C421.0,482.2 421.1,482.0 421.8,482.4C422.4,482.7 423.8,481.8 425.0,480.3C426.7,478.2 427.5,477.8 428.7,478.6C432.3,480.9 432.5,482.7 429.6,486.5C427.4,489.4 427.1,490.4 428.0,491.5C430.0,493.9 431.8,493.2 434.6,489.0C437.1,485.2 437.3,485.1 439.6,486.7C442.4,488.5 442.5,489.5 440.5,493.4C438.8,496.6 438.6,499.0 439.9,499.0C440.4,499.0 441.5,499.2 442.2,499.5C443.1,499.9 444.2,498.5 445.5,495.5C447.2,491.3 447.6,490.9 449.9,491.5C453.9,492.5 454.1,493.2 452.4,498.4C450.6,503.7 450.6,503.8 454.1,504.2C456.2,504.5 456.6,504.0 457.4,499.8C458.3,495.2 458.5,495.0 461.6,495.0C465.7,495.0 466.0,495.5 465.0,501.0C464.5,503.5 464.4,505.8 464.7,506.3C465.5,507.6 470.5,506.7 470.6,505.2Z',
  stickRingRight: 'M1023.5,736.0C996.0,732.0 972.1,714.4 959.5,688.7C953.1,675.7 951.0,666.5 951.0,651.5C951.0,612.9 974.8,580.9 1012.5,569.0C1022.4,565.9 1042.8,565.1 1053.4,567.4C1113.0,580.7 1140.6,648.6 1106.8,699.1C1088.6,726.4 1056.0,740.8 1023.5,736.0Z M1032.0,727.5L1032.5,722.5L1037.8,722.2L1043.0,721.9L1043.0,726.9C1043.0,731.9 1043.1,732.0 1046.0,732.0L1049.0,732.0L1048.4,726.5C1047.8,721.4 1047.9,721.0 1049.9,720.9C1051.0,720.8 1052.5,720.7 1053.2,720.6C1053.9,720.5 1054.9,722.5 1055.5,725.0C1056.5,728.9 1057.0,729.5 1059.0,729.2C1062.3,728.9 1062.3,728.8 1060.6,723.2L1059.2,718.1L1062.3,717.1C1065.7,715.9 1066.1,716.2 1068.2,721.8C1069.4,725.1 1070.5,725.6 1073.0,724.0C1074.2,723.2 1074.2,722.4 1072.4,718.2L1070.3,713.4L1073.2,711.7L1076.1,710.0L1078.8,714.5C1081.9,719.6 1082.1,719.7 1084.4,717.1C1086.1,715.3 1086.1,715.0 1084.5,712.6C1083.5,711.2 1082.3,710.3 1081.7,710.7C1081.2,711.0 1081.0,710.8 1081.4,710.2C1081.7,709.6 1081.5,708.8 1080.9,708.5C1079.8,707.8 1083.5,703.0 1085.2,703.0C1085.6,703.0 1087.5,704.6 1089.3,706.6C1092.5,710.2 1092.5,710.2 1094.4,708.1C1096.2,706.1 1096.1,706.0 1092.5,702.7C1088.8,699.3 1088.8,699.3 1090.5,696.6C1092.6,693.4 1092.3,693.3 1097.1,697.2C1101.1,700.4 1101.2,700.4 1102.6,698.5C1104.6,695.8 1104.5,695.6 1100.0,692.6C1097.8,691.2 1096.0,689.7 1096.0,689.4C1096.0,688.9 1097.9,684.9 1098.5,684.2C1098.7,684.0 1100.7,684.8 1103.0,686.0C1107.5,688.3 1110.6,688.0 1109.6,685.4C1109.3,684.6 1109.4,684.2 1110.0,684.5C1110.6,684.8 1111.0,684.7 1111.0,684.2C1111.0,683.7 1108.7,682.3 1106.0,681.2C1101.1,679.1 1101.0,679.1 1102.2,676.3C1102.9,674.8 1103.5,673.3 1103.7,673.1C1103.8,672.9 1106.0,673.3 1108.5,674.0C1113.5,675.4 1113.5,675.4 1114.4,672.4C1115.0,670.6 1114.4,670.1 1110.5,669.0C1105.2,667.5 1104.7,667.0 1105.6,663.4C1106.3,660.8 1106.5,660.8 1111.7,661.3C1117.1,661.9 1117.1,661.9 1116.8,659.2C1116.5,656.8 1116.0,656.5 1111.6,656.0C1106.9,655.5 1106.6,655.3 1106.3,652.4C1106.0,649.6 1106.2,649.2 1109.1,648.6C1110.8,648.3 1113.3,648.0 1114.6,648.0C1116.5,648.0 1117.0,647.5 1117.0,645.5C1117.0,643.0 1116.9,643.0 1111.5,643.6C1106.4,644.2 1106.0,644.1 1106.0,642.2C1106.0,641.1 1105.7,639.5 1105.4,638.6C1105.0,637.5 1105.3,637.0 1106.4,637.0C1107.3,637.0 1108.0,636.6 1108.0,636.1C1108.0,635.7 1109.0,635.5 1110.2,635.7C1113.6,636.2 1115.4,634.6 1114.6,631.7C1114.0,629.3 1114.0,629.3 1109.5,630.8C1104.5,632.4 1103.5,632.0 1102.5,627.9C1101.9,625.7 1102.2,625.2 1104.4,624.6C1111.1,622.9 1112.2,622.2 1110.9,619.8C1110.3,618.5 1109.6,617.4 1109.5,617.3C1109.4,617.1 1107.5,617.9 1105.2,619.0C1103.0,620.1 1100.7,621.0 1100.3,621.0C1099.4,621.0 1096.5,615.1 1097.1,614.6C1097.3,614.5 1099.2,613.3 1101.2,612.1C1105.4,609.6 1105.6,609.2 1103.7,606.6C1102.5,605.0 1102.2,605.1 1098.3,607.9L1094.1,611.0L1092.5,608.8C1090.3,605.6 1090.6,604.5 1094.4,601.3C1097.8,598.6 1097.8,598.4 1096.2,596.2L1094.5,593.9L1090.4,598.0L1086.3,602.0L1084.0,599.5L1081.7,597.0L1084.8,593.1C1088.6,588.4 1088.6,588.4 1085.9,587.0C1084.2,586.0 1083.5,586.3 1081.4,588.7C1080.1,590.2 1079.0,591.8 1079.0,592.2C1079.0,593.5 1075.6,593.0 1073.7,591.6C1072.1,590.3 1072.1,590.0 1074.5,585.7C1077.1,581.1 1077.1,581.1 1075.0,580.0C1072.4,578.6 1071.4,579.2 1069.0,584.0C1067.0,588.0 1065.8,588.2 1061.2,585.4C1061.0,585.3 1061.8,582.9 1062.9,580.1L1064.8,575.0L1062.5,574.4C1059.3,573.6 1058.3,574.4 1057.6,578.5C1056.8,582.6 1055.9,583.3 1052.4,582.4C1049.9,581.8 1049.8,581.6 1050.5,576.4C1051.1,571.1 1051.1,571.0 1048.6,571.0C1046.3,571.0 1046.0,571.5 1045.4,576.0C1044.8,580.9 1044.7,581.0 1041.4,581.0L1038.0,581.0L1038.0,575.5C1038.0,570.1 1038.0,570.0 1035.0,570.0C1032.0,570.0 1032.0,570.0 1032.2,575.2C1032.5,580.3 1032.4,580.4 1029.3,581.1C1025.8,581.8 1025.0,580.9 1025.0,576.2C1025.0,572.3 1023.6,570.7 1021.1,571.5C1018.8,572.2 1018.7,572.8 1019.9,578.3C1020.9,582.3 1020.8,582.4 1016.8,583.4C1014.3,584.0 1014.0,583.7 1012.5,579.0C1011.6,576.2 1010.7,574.0 1010.5,574.0C1010.3,574.0 1009.0,574.5 1007.7,575.1L1005.3,576.2L1007.3,581.1C1009.6,586.5 1009.5,587.0 1005.4,587.3C1003.0,587.5 1002.3,586.9 1000.8,583.8C998.9,579.8 997.0,579.0 995.1,581.4C994.1,582.6 994.4,583.7 996.5,587.0C998.0,589.3 999.0,591.3 998.8,591.4C993.8,595.1 993.9,595.1 990.1,591.0C986.8,587.3 986.3,587.1 984.6,588.5C982.7,589.9 982.7,590.1 985.9,594.6L989.2,599.1L986.9,600.8C985.6,601.7 984.4,602.5 984.3,602.5C984.3,602.5 982.6,601.0 980.5,599.2C977.6,596.5 976.6,596.1 975.4,597.0C973.3,598.8 973.6,600.1 977.5,604.0C981.1,607.6 981.1,607.7 979.2,610.0C977.4,612.2 977.3,612.2 974.7,610.6C973.3,609.6 971.5,609.2 970.9,609.6C970.2,610.0 970.0,609.9 970.4,609.2C971.5,607.4 968.9,606.7 967.2,608.4C965.8,609.8 965.8,610.1 967.5,612.0C968.5,613.1 970.0,613.8 970.7,613.5C971.5,613.3 971.8,613.4 971.5,613.9C971.2,614.5 971.7,615.3 972.6,615.8C973.8,616.5 974.0,617.3 973.4,619.1C973.0,620.4 972.7,621.8 972.8,622.2C973.0,623.1 971.1,622.6 966.6,620.7C962.2,618.8 961.0,618.6 961.0,619.9C961.0,620.4 960.7,621.5 960.4,622.4C960.0,623.4 960.5,624.2 961.6,624.6C969.9,627.6 970.0,627.7 968.8,631.0C968.0,633.5 967.3,634.1 965.6,633.7C957.3,631.8 957.3,631.8 956.8,634.4C956.3,637.1 956.7,637.4 963.0,638.5C966.4,639.1 966.6,639.3 966.2,642.7L965.8,646.2L960.4,645.8C955.1,645.4 955.0,645.4 955.0,648.1C955.0,650.8 955.3,650.9 960.2,651.2C965.3,651.5 965.5,651.6 965.8,654.7C966.1,657.8 966.1,657.8 960.5,658.5C956.2,659.1 955.0,659.6 955.4,660.7C955.7,661.5 956.0,662.6 956.0,663.2C956.0,663.8 958.1,663.9 961.5,663.5L967.0,662.8L967.0,666.4C967.0,669.8 966.8,670.0 962.4,671.1C958.2,672.2 957.9,672.5 958.5,674.9C959.4,678.4 959.1,678.3 964.4,676.0L969.1,674.0L970.5,677.3L971.8,680.5L967.0,683.0C962.2,685.5 961.8,686.5 964.6,689.9C964.8,690.1 966.9,689.1 969.3,687.7L973.7,685.1L975.8,688.0L978.0,690.9L973.5,694.1C969.3,697.2 969.2,697.3 970.7,699.6L972.2,702.0L976.0,699.0C980.5,695.4 980.7,695.4 983.0,698.2C984.8,700.5 984.8,700.5 981.3,704.2C977.7,707.9 977.7,708.0 979.5,710.0L981.4,712.1L984.9,707.9L988.5,703.8L991.2,705.9L993.9,708.1L990.8,712.6C987.9,716.9 987.9,717.2 989.6,718.5C992.3,720.5 992.4,720.4 995.4,716.0C998.2,711.7 999.5,711.3 1002.3,713.4C1003.9,714.7 1003.9,715.0 1001.9,719.4C1000.8,722.0 1000.0,724.2 1000.2,724.3C1000.3,724.4 1001.5,725.0 1002.7,725.7C1004.7,726.8 1004.9,726.6 1006.6,722.0C1008.5,716.8 1010.1,715.9 1013.3,718.3C1014.9,719.4 1015.0,719.9 1013.5,723.9C1011.8,728.9 1012.2,730.0 1015.5,730.0C1017.6,730.0 1018.1,729.4 1018.6,726.1C1019.5,720.6 1020.1,719.9 1023.5,720.8C1026.3,721.6 1026.4,721.9 1026.1,726.5C1025.8,731.4 1026.9,733.2 1030.0,732.7C1031.0,732.6 1031.7,730.9 1032.0,727.5Z M1082.1,590.3C1082.8,589.1 1083.6,588.3 1083.9,588.6C1084.2,588.8 1083.6,589.8 1082.6,590.8C1080.9,592.4 1080.8,592.4 1082.1,590.3Z',
  dpadOuter: 'M629.4,754.6L626.0,751.2L626.0,718.6L626.0,686.0L594.2,686.0C559.3,686.0 558.7,685.9 555.7,680.0C554.1,676.9 554.0,673.7 554.2,650.3L554.5,624.0L557.3,621.3L560.0,618.5L592.8,618.0L625.5,617.5L626.0,585.0C626.5,551.2 626.8,549.3 631.0,547.0C632.1,546.4 643.5,546.0 660.4,546.0L687.9,546.0L690.7,548.4L693.5,550.8L694.0,584.2L694.5,617.5L727.1,617.8L759.8,618.0L762.2,620.5C765.6,623.9 766.0,626.9 766.0,653.3C766.0,677.0 765.5,680.7 761.5,684.0C760.0,685.2 754.1,685.6 727.1,686.0L694.5,686.5L694.0,719.0C693.5,753.8 693.3,754.6 688.3,756.9C686.8,757.6 676.1,758.0 659.4,758.0L632.8,758.0L629.4,754.6Z',
  dpadInner: 'M633.3,753.2C630.5,751.4 630.0,746.2 630.0,715.6C630.0,692.7 629.7,684.1 628.8,683.2C627.9,682.3 619.1,682.0 595.3,682.0C571.4,682.0 563.0,681.7 563.0,680.8C563.0,680.2 562.7,680.0 562.3,680.3C559.6,683.1 559.0,678.2 559.0,651.4C559.0,625.4 559.1,624.0 560.9,623.0C562.2,622.4 574.7,622.0 594.9,622.0C622.6,622.0 627.1,621.8 628.4,620.4C629.8,619.1 630.0,614.6 630.0,586.4C630.0,555.3 630.1,553.9 632.0,552.0C633.9,550.1 635.3,550.0 660.0,550.0C684.7,550.0 686.1,550.1 688.0,552.0C689.9,553.9 690.0,555.3 690.0,586.4C690.0,614.6 690.2,619.1 691.6,620.4C692.9,621.8 697.4,622.0 725.1,622.0C745.3,622.0 757.8,622.4 759.1,623.0C762.3,624.8 762.0,678.2 758.8,680.4C756.9,681.8 751.9,682.0 724.5,682.0C700.9,682.0 692.1,682.3 691.2,683.2C690.3,684.1 690.0,692.8 690.0,716.3C690.0,747.8 689.7,751.2 686.6,753.2C685.1,754.2 634.8,754.2 633.3,753.2Z M693.4,713.5C693.4,699.2 693.6,693.5 693.7,700.8C693.9,708.1 693.9,719.8 693.7,726.8C693.6,733.8 693.4,727.8 693.4,713.5Z M554.4,651.5C554.4,637.2 554.6,631.5 554.7,638.8C554.9,646.1 554.9,657.8 554.7,664.8C554.6,671.8 554.4,665.8 554.4,651.5Z M765.4,652.5C765.4,638.8 765.6,633.0 765.7,639.7C765.9,646.4 765.9,657.6 765.7,664.7C765.6,671.7 765.4,666.2 765.4,652.5Z M693.5,616.7C693.2,616.0 693.1,602.9 693.2,587.5L693.5,559.5L694.0,588.8C694.3,604.8 694.4,618.0 694.2,618.0C694.1,618.0 693.7,617.4 693.5,616.7Z',
  letterY: 'M1213.8,351.3C1212.2,350.9 1212.0,349.5 1212.0,340.8L1212.0,330.8L1204.1,316.6C1199.8,308.9 1195.5,301.0 1194.6,299.2L1192.9,296.0L1199.5,296.0L1206.0,296.0L1211.7,307.5C1214.9,313.8 1217.7,319.0 1218.1,319.0C1218.4,319.0 1221.1,313.8 1224.0,307.5L1229.3,296.0L1235.2,296.0C1238.9,296.0 1241.0,296.4 1241.0,297.1C1241.0,298.2 1234.7,310.4 1226.6,325.0C1223.9,329.9 1223.5,331.7 1223.0,341.0L1222.5,351.5L1219.0,351.7C1217.1,351.7 1214.7,351.6 1213.8,351.3Z',
  letterX: 'M1127.5,450.8C1126.1,449.7 1123.6,446.0 1121.8,442.5C1117.1,433.0 1116.3,433.1 1111.1,443.0C1106.3,452.1 1106.5,452.0 1099.9,452.0C1093.8,452.0 1092.3,450.7 1095.5,448.0C1096.3,447.3 1097.0,446.4 1097.0,445.9C1097.0,445.4 1098.6,442.6 1100.5,439.6C1102.4,436.6 1104.0,433.8 1104.0,433.4C1104.0,433.0 1105.1,431.2 1106.5,429.4C1109.0,426.1 1109.8,421.6 1108.1,420.5C1107.5,420.2 1106.5,418.7 1105.7,417.2C1104.9,415.7 1102.2,410.9 1099.7,406.5C1096.8,401.6 1095.4,398.2 1096.0,397.6C1096.5,397.1 1099.0,396.8 1101.6,396.9C1106.8,397.0 1107.5,397.7 1111.9,406.0C1116.1,414.1 1117.7,414.6 1120.6,408.7C1123.8,401.9 1125.7,398.8 1127.1,397.9C1128.9,396.8 1137.7,396.7 1138.4,397.9C1138.8,398.4 1137.4,401.5 1135.5,404.7C1123.0,425.1 1123.5,423.0 1128.5,431.0C1130.4,434.0 1132.5,437.6 1133.1,439.0C1133.6,440.4 1135.2,442.9 1136.6,444.7C1138.9,447.7 1139.8,451.9 1138.2,452.1C1130.6,452.7 1129.7,452.5 1127.5,450.8Z',
  letterB: 'M1299.0,452.2L1296.5,451.4L1296.5,425.1C1296.5,405.0 1296.8,398.6 1297.7,397.8C1298.5,397.1 1304.7,396.8 1314.2,396.9C1330.9,397.1 1334.5,398.0 1338.0,403.0C1341.0,407.3 1340.8,415.3 1337.4,419.2L1334.9,422.3L1338.1,425.6C1340.9,428.5 1341.4,429.9 1341.8,434.8C1342.1,439.7 1341.8,441.3 1339.9,444.4C1336.0,450.3 1331.6,451.8 1315.5,452.4C1307.8,452.7 1300.4,452.6 1299.0,452.2Z M1328.1,440.1C1330.8,436.7 1330.5,432.6 1327.4,430.1C1325.3,428.4 1323.3,428.0 1317.6,428.0C1313.3,428.0 1309.9,428.5 1309.2,429.2C1307.9,430.5 1307.6,438.7 1308.6,441.5C1309.2,442.9 1310.5,443.1 1317.7,442.8C1325.2,442.5 1326.4,442.2 1328.1,440.1Z M1326.5,417.0C1327.4,416.3 1328.0,414.1 1328.0,411.9C1328.0,408.5 1327.6,407.8 1325.3,406.9C1323.9,406.4 1319.5,406.0 1315.6,406.2L1308.5,406.5L1308.2,410.7C1308.0,413.0 1308.4,415.9 1309.0,417.1C1310.1,419.1 1310.8,419.2 1317.6,418.8C1321.6,418.5 1325.6,417.7 1326.5,417.0Z',
  letterA: 'M1232.5,552.9C1230.2,552.3 1228.9,550.8 1227.0,546.8L1224.5,541.5L1216.1,541.2C1206.7,540.9 1203.7,542.1 1202.5,546.7C1201.2,552.1 1196.8,554.4 1191.6,552.4C1189.9,551.7 1189.5,549.0 1190.9,547.5C1191.4,546.9 1192.3,544.9 1192.9,543.0C1193.4,541.1 1196.1,533.4 1198.8,526.0C1208.4,499.6 1209.4,498.0 1216.0,498.0C1219.0,498.0 1220.3,498.6 1221.9,500.6C1223.1,502.1 1224.0,503.8 1224.0,504.4C1224.0,505.0 1226.3,511.6 1229.1,519.0C1240.9,549.8 1241.5,552.2 1238.4,553.4C1236.6,554.1 1236.4,554.1 1232.5,552.9Z M1220.9,530.7C1222.0,529.3 1220.2,522.7 1216.8,515.8C1215.1,512.3 1214.8,512.3 1213.2,516.2C1212.5,518.0 1211.2,521.0 1210.4,522.8C1208.7,526.8 1208.6,530.7 1210.2,531.3C1212.9,532.4 1219.8,532.0 1220.9,530.7Z',
} as const


/** Xbox letters are paths so they match the reference artwork exactly. */
const XBOX_GLYPHS: Record<number, string> = {
  [BIT.A]: PAD_ART.letterA,
  [BIT.B]: PAD_ART.letterB,
  [BIT.X]: PAD_ART.letterX,
  [BIT.Y]: PAD_ART.letterY,
}
const xboxGlyphs = computed(() => (props.style === 'xbox' ? XBOX_GLYPHS : null))

function active(bit: number): boolean {
  return props.connected && (props.pad.buttons & bit) !== 0
}

function faceGlyph(bit: number): string {
  return faceLabel(props.style, bit)
}

function knobTransform(x: number, y: number): string {
  const tx = ((Number(x) / 32767) * 41).toFixed(1)
  const ty = ((Number(y) / 32767) * 41).toFixed(1)
  return `translate(${tx} ${ty})`
}

// ---- interaction (test page) -------------------------------------------
// Pointer capture keeps a press alive while the pointer leaves the button, so
// dragging from one face button to another does not leave the first one stuck.

function press(bit: number, event: PointerEvent) {
  if (!props.interactive) return
  ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  emit('button', bit, true)
}

function release(bit: number) {
  if (!props.interactive) return
  emit('button', bit, false)
}

function onKey(bit: number, event: KeyboardEvent) {
  if (!props.interactive) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  event.preventDefault()
  emit('button', bit, true)
}

function onKeyUp(bit: number, event: KeyboardEvent) {
  if (!props.interactive) return
  if (event.key !== 'Enter' && event.key !== ' ') return
  emit('button', bit, false)
}

/** Trigger buttons are clicks; a long press ramps the analog value in TS. */
const rampTimers = new Map<'lt' | 'rt', number>()

function stopRamp(which: 'lt' | 'rt') {
  const timer = rampTimers.get(which)
  if (timer !== undefined) {
    window.clearInterval(timer)
    rampTimers.delete(which)
  }
}

/**
 * A trigger press ramps 0 -> 255 over `TRIGGER_PULL_MS`, the way squeezing a
 * real analog trigger does. Wheel speed is level-dependent in the engine, so a
 * ramp is visible in the output trace; a release drops straight to 0.
 */
const TRIGGER_PULL_MS = 420

function pullTrigger(which: 'lt' | 'rt', event: PointerEvent | KeyboardEvent) {
  if (!props.interactive) return
  if (event instanceof PointerEvent) {
    ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  }
  stopRamp(which)
  const startedAt = performance.now()
  emit('trigger', which, 0)
  const timer = window.setInterval(() => {
    const held = performance.now() - startedAt
    if (held >= TRIGGER_PULL_MS) {
      stopRamp(which)
      emit('trigger', which, 255)
      return
    }
    emit('trigger', which, Math.round((held / TRIGGER_PULL_MS) * 255))
  }, 40)
  rampTimers.set(which, timer)
}

function releaseTrigger(which: 'lt' | 'rt') {
  if (!props.interactive) return
  stopRamp(which)
  emit('trigger', which, 0)
}

// ---- analog sticks ------------------------------------------------------

const STICK_RADIUS = 100

function moveStick(which: 'left' | 'right', cx: number, cy: number, event: PointerEvent) {
  if (!props.interactive) return
  const svg = (event.currentTarget as SVGElement | null)?.ownerSVGElement
  if (!svg) return
  const point = svg.createSVGPoint()
  point.x = event.clientX
  point.y = event.clientY
  const matrix = svg.getScreenCTM()
  if (!matrix) return
  const local = point.matrixTransform(matrix.inverse())
  let dx = local.x - cx
  let dy = local.y - cy
  const magnitude = Math.hypot(dx, dy)
  if (magnitude > STICK_RADIUS) {
    dx = (dx / magnitude) * STICK_RADIUS
    dy = (dy / magnitude) * STICK_RADIUS
  }
  emit('stick', which, Math.round((dx / STICK_RADIUS) * 32767), Math.round((dy / STICK_RADIUS) * 32767))
}

function grabStick(which: 'left' | 'right', cx: number, cy: number, event: PointerEvent) {
  if (!props.interactive) return
  ;(event.currentTarget as Element | null)?.setPointerCapture?.(event.pointerId)
  moveStick(which, cx, cy, event)
}

function releaseStick(which: 'left' | 'right') {
  if (!props.interactive) return
  emit('stick', which, 0, 0)
}
</script>

<template>
  <div class="relative flex min-h-0 flex-1 items-center justify-center overflow-hidden">
    <svg
      class="controller-svg block size-full select-none"
      :class="connected ? '' : 'opacity-40 saturate-50'"
      viewBox="-100 -41 1900 1290"
      preserveAspectRatio="xMidYMid meet"
      role="img"
      aria-label="实时手柄状态"
    >
      <defs>
        <!-- Activated buttons light up with a soft clay gradient instead of a flat fill. -->
        <radialGradient id="pad-active" cx="50%" cy="50%" r="50%">
          <stop offset="0" class="pad-active-from" />
          <stop offset="1" class="pad-active-to" />
        </radialGradient>
        <!-- Each d-pad arm fades from its outer edge toward the pad centre. -->
        <linearGradient id="pad-active-up" gradientUnits="userSpaceOnUse" x1="659.5" y1="546" x2="659.5" y2="617.5">
          <stop offset="0" class="pad-active-from" />
          <stop offset="1" class="pad-active-to" />
        </linearGradient>
        <linearGradient id="pad-active-down" gradientUnits="userSpaceOnUse" x1="659.5" y1="758" x2="659.5" y2="686">
          <stop offset="0" class="pad-active-from" />
          <stop offset="1" class="pad-active-to" />
        </linearGradient>
        <linearGradient id="pad-active-left" gradientUnits="userSpaceOnUse" x1="554" y1="651" x2="626" y2="651">
          <stop offset="0" class="pad-active-from" />
          <stop offset="1" class="pad-active-to" />
        </linearGradient>
        <linearGradient id="pad-active-right" gradientUnits="userSpaceOnUse" x1="766" y1="651" x2="694" y2="651">
          <stop offset="0" class="pad-active-from" />
          <stop offset="1" class="pad-active-to" />
        </linearGradient>
        <!-- Each direction keeps its highlight to its own arm, leaving the shared centre untouched. -->
        <clipPath id="pad-dpad-up">
          <rect x="626" y="546" width="68" height="71.5" />
        </clipPath>
        <clipPath id="pad-dpad-down">
          <rect x="626" y="686" width="68" height="72" />
        </clipPath>
        <clipPath id="pad-dpad-left">
          <rect x="554" y="617.5" width="72" height="68.5" />
        </clipPath>
        <clipPath id="pad-dpad-right">
          <rect x="694" y="617.5" width="72" height="68.5" />
        </clipPath>
      </defs>

      <!-- Triggers sit behind the top shell. -->
      <g
        class="pad-btn trigger"
        :class="{ 'is-on': ltOn, 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="LT"
        @pointerdown="pullTrigger('lt', $event)"
        @pointerup="releaseTrigger('lt')"
        @pointercancel="releaseTrigger('lt')"
        @pointerleave="releaseTrigger('lt')"
        @keydown.enter.prevent="pullTrigger('lt', $event)"
        @keyup.enter.prevent="releaseTrigger('lt')"
        @keydown.space.prevent="pullTrigger('lt', $event)"
        @keyup.space.prevent="releaseTrigger('lt')"
      >
        <path class="trigger-bg" :d="PAD_ART.triggerLeft" />
        <path class="trigger-fill" :d="PAD_ART.triggerLeft" :style="{ opacity: ltOpacity }" />
      </g>
      <g
        class="pad-btn trigger"
        :class="{ 'is-on': rtOn, 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="RT"
        @pointerdown="pullTrigger('rt', $event)"
        @pointerup="releaseTrigger('rt')"
        @pointercancel="releaseTrigger('rt')"
        @pointerleave="releaseTrigger('rt')"
        @keydown.enter.prevent="pullTrigger('rt', $event)"
        @keyup.enter.prevent="releaseTrigger('rt')"
        @keydown.space.prevent="pullTrigger('rt', $event)"
        @keyup.space.prevent="releaseTrigger('rt')"
      >
        <path class="trigger-bg" :d="PAD_ART.triggerRight" />
        <path class="trigger-fill" :d="PAD_ART.triggerRight" :style="{ opacity: rtOpacity }" />
      </g>

      <!-- Controller silhouette. -->
      <path class="pad-body" :d="PAD_ART.body" />

      <!-- LB bumper shoulder. -->
      <g
        class="pad-btn shoulder"
        :class="{ 'is-on': active(BIT.LB), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="LB"
        @pointerdown="press(BIT.LB, $event)"
        @pointerup="release(BIT.LB)"
        @pointercancel="release(BIT.LB)"
        @keydown="onKey(BIT.LB, $event)"
        @keyup="onKeyUp(BIT.LB, $event)"
      >
        <path class="shoulder-shape" :d="PAD_ART.shoulderLeft" />
      </g>

      <!-- Raised centre shell with the guide button. -->
      <path class="pad-shell" :d="PAD_ART.shellTop" />
      <g class="guide" aria-hidden="true">
        <path class="guide-logo" :d="PAD_ART.guide" fill-rule="evenodd" />
      </g>

      <!-- RB bumper shoulder. -->
      <g
        class="pad-btn shoulder"
        :class="{ 'is-on': active(BIT.RB), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="RB"
        @pointerdown="press(BIT.RB, $event)"
        @pointerup="release(BIT.RB)"
        @pointercancel="release(BIT.RB)"
        @keydown="onKey(BIT.RB, $event)"
        @keyup="onKeyUp(BIT.RB, $event)"
      >
        <path class="shoulder-shape" :d="PAD_ART.shoulderRight" />
      </g>

      <!-- Left stick. Pressing it is L3. -->
      <g
        class="stick"
        :class="{ 'is-on': active(BIT.L3), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="左摇杆，按下为 L3"
        @pointerdown="grabStick('left', 474, 424.5, $event)"
        @pointermove="moveStick('left', 474, 424.5, $event)"
        @pointerup="releaseStick('left')"
        @pointercancel="releaseStick('left')"
      >
        <circle class="stick-hit" cx="474" cy="424.5" r="113" />
        <circle class="stick-well" cx="474" cy="424.5" r="113" />
        <g class="stick-knob" :transform="knobTransform(pad.lx, pad.ly)">
          <circle class="stick-cap" cx="474" cy="424.5" r="86" />
          <path class="stick-ticks" :d="PAD_ART.stickRingLeft" fill-rule="evenodd" />
        </g>
      </g>

      <!-- D-pad: shared plate and cross, with one hit target per arm. -->
      <g class="dpad">
        <circle class="dpad-plate" cx="659.5" cy="651" r="127" />
        <path class="dpad-outline" :d="PAD_ART.dpadOuter" />
        <path class="dpad-plus" :d="PAD_ART.dpadInner" />
        <g
          class="pad-btn dpad-btn dpad-up"
          :class="{ 'is-on': active(BIT.UP), 'is-interactive': interactive }"
          :tabindex="interactive ? 0 : undefined"
          :role="interactive ? 'button' : undefined"
          aria-label="D-Pad Up"
          @pointerdown="press(BIT.UP, $event)"
          @pointerup="release(BIT.UP)"
          @pointercancel="release(BIT.UP)"
          @keydown="onKey(BIT.UP, $event)"
          @keyup="onKeyUp(BIT.UP, $event)"
        >
          <g clip-path="url(#pad-dpad-up)">
            <path class="dpad-arm" :d="PAD_ART.dpadInner" />
          </g>
        </g>
        <g
          class="pad-btn dpad-btn dpad-down"
          :class="{ 'is-on': active(BIT.DOWN), 'is-interactive': interactive }"
          :tabindex="interactive ? 0 : undefined"
          :role="interactive ? 'button' : undefined"
          aria-label="D-Pad Down"
          @pointerdown="press(BIT.DOWN, $event)"
          @pointerup="release(BIT.DOWN)"
          @pointercancel="release(BIT.DOWN)"
          @keydown="onKey(BIT.DOWN, $event)"
          @keyup="onKeyUp(BIT.DOWN, $event)"
        >
          <g clip-path="url(#pad-dpad-down)">
            <path class="dpad-arm" :d="PAD_ART.dpadInner" />
          </g>
        </g>
        <g
          class="pad-btn dpad-btn dpad-left"
          :class="{ 'is-on': active(BIT.LEFT), 'is-interactive': interactive }"
          :tabindex="interactive ? 0 : undefined"
          :role="interactive ? 'button' : undefined"
          aria-label="D-Pad Left"
          @pointerdown="press(BIT.LEFT, $event)"
          @pointerup="release(BIT.LEFT)"
          @pointercancel="release(BIT.LEFT)"
          @keydown="onKey(BIT.LEFT, $event)"
          @keyup="onKeyUp(BIT.LEFT, $event)"
        >
          <g clip-path="url(#pad-dpad-left)">
            <path class="dpad-arm" :d="PAD_ART.dpadInner" />
          </g>
        </g>
        <g
          class="pad-btn dpad-btn dpad-right"
          :class="{ 'is-on': active(BIT.RIGHT), 'is-interactive': interactive }"
          :tabindex="interactive ? 0 : undefined"
          :role="interactive ? 'button' : undefined"
          aria-label="D-Pad Right"
          @pointerdown="press(BIT.RIGHT, $event)"
          @pointerup="release(BIT.RIGHT)"
          @pointercancel="release(BIT.RIGHT)"
          @keydown="onKey(BIT.RIGHT, $event)"
          @keyup="onKeyUp(BIT.RIGHT, $event)"
        >
          <g clip-path="url(#pad-dpad-right)">
            <path class="dpad-arm" :d="PAD_ART.dpadInner" />
          </g>
        </g>
      </g>

      <!-- View / Menu buttons. -->
      <g
        class="pad-btn mini"
        :class="{ 'is-on': active(BIT.BACK), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="返回"
        @pointerdown="press(BIT.BACK, $event)"
        @pointerup="release(BIT.BACK)"
        @pointercancel="release(BIT.BACK)"
        @keydown="onKey(BIT.BACK, $event)"
        @keyup="onKeyUp(BIT.BACK, $event)"
      >
        <circle class="mini-disc" cx="745" cy="419.5" r="35.5" />
        <g class="mini-icon" transform="translate(745 419.5) scale(1.2) translate(-12 -12)">
          <rect width="14" height="14" x="8" y="8" rx="2" ry="2" />
          <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />
        </g>
      </g>
      <g
        class="pad-btn mini"
        :class="{ 'is-on': active(BIT.START), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        aria-label="开始"
        @pointerdown="press(BIT.START, $event)"
        @pointerup="release(BIT.START)"
        @pointercancel="release(BIT.START)"
        @keydown="onKey(BIT.START, $event)"
        @keyup="onKeyUp(BIT.START, $event)"
      >
        <circle class="mini-disc" cx="949" cy="419.5" r="35.5" />
        <g class="mini-icon" transform="translate(949 419.5) scale(1.2) translate(-12 -12)">
          <path d="M4 5h16M4 12h16M4 19h16" />
        </g>
      </g>

      <!-- Face buttons, coloured like the letters printed on an Xbox pad. -->
      <g
        class="pad-btn face face-y"
        :class="{ 'is-on': active(BIT.Y), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.Y)"
        @pointerdown="press(BIT.Y, $event)"
        @pointerup="release(BIT.Y)"
        @pointercancel="release(BIT.Y)"
        @keydown="onKey(BIT.Y, $event)"
        @keyup="onKeyUp(BIT.Y, $event)"
      >
        <circle class="face-disc" cx="1216.5" cy="324" r="50" />
        <path v-if="xboxGlyphs" class="face-letter" :d="xboxGlyphs[BIT.Y]" fill-rule="evenodd" />
        <text v-else class="face-letter" x="1216.5" y="324">{{ faceGlyph(BIT.Y) }}</text>
      </g>
      <g
        class="pad-btn face face-b"
        :class="{ 'is-on': active(BIT.B), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.B)"
        @pointerdown="press(BIT.B, $event)"
        @pointerup="release(BIT.B)"
        @pointercancel="release(BIT.B)"
        @keydown="onKey(BIT.B, $event)"
        @keyup="onKeyUp(BIT.B, $event)"
      >
        <circle class="face-disc" cx="1316.5" cy="424.5" r="50" />
        <path v-if="xboxGlyphs" class="face-letter" :d="xboxGlyphs[BIT.B]" fill-rule="evenodd" />
        <text v-else class="face-letter" x="1316.5" y="424.5">{{ faceGlyph(BIT.B) }}</text>
      </g>
      <g
        class="pad-btn face face-a"
        :class="{ 'is-on': active(BIT.A), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.A)"
        @pointerdown="press(BIT.A, $event)"
        @pointerup="release(BIT.A)"
        @pointercancel="release(BIT.A)"
        @keydown="onKey(BIT.A, $event)"
        @keyup="onKeyUp(BIT.A, $event)"
      >
        <circle class="face-disc" cx="1216.5" cy="525.5" r="50" />
        <path v-if="xboxGlyphs" class="face-letter" :d="xboxGlyphs[BIT.A]" fill-rule="evenodd" />
        <text v-else class="face-letter" x="1216.5" y="525.5">{{ faceGlyph(BIT.A) }}</text>
      </g>
      <g
        class="pad-btn face face-x"
        :class="{ 'is-on': active(BIT.X), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'button' : undefined"
        :aria-label="faceGlyph(BIT.X)"
        @pointerdown="press(BIT.X, $event)"
        @pointerup="release(BIT.X)"
        @pointercancel="release(BIT.X)"
        @keydown="onKey(BIT.X, $event)"
        @keyup="onKeyUp(BIT.X, $event)"
      >
        <circle class="face-disc" cx="1115.5" cy="424.5" r="50" />
        <path v-if="xboxGlyphs" class="face-letter" :d="xboxGlyphs[BIT.X]" fill-rule="evenodd" />
        <text v-else class="face-letter" x="1115.5" y="424.5">{{ faceGlyph(BIT.X) }}</text>
      </g>

      <!-- Right stick. Pressing it is R3. -->
      <g
        class="stick"
        :class="{ 'is-on': active(BIT.R3), 'is-interactive': interactive }"
        :tabindex="interactive ? 0 : undefined"
        :role="interactive ? 'slider' : undefined"
        aria-label="右摇杆，按下为 R3"
        @pointerdown="grabStick('right', 1035.5, 651, $event)"
        @pointermove="moveStick('right', 1035.5, 651, $event)"
        @pointerup="releaseStick('right')"
        @pointercancel="releaseStick('right')"
      >
        <circle class="stick-hit" cx="1035.5" cy="651" r="113" />
        <circle class="stick-well" cx="1035.5" cy="651" r="113" />
        <g class="stick-knob" :transform="knobTransform(pad.rx, pad.ry)">
          <circle class="stick-cap" cx="1035.5" cy="651" r="86" />
          <path class="stick-ticks" :d="PAD_ART.stickRingRight" fill-rule="evenodd" />
        </g>
      </g>
    </svg>

    <div
      class="controller-status absolute inset-x-0 bottom-4 flex justify-center px-6"
      :class="connected ? 'is-connected' : 'is-disconnected'"
      role="status"
      aria-live="polite"
    >
      <span class="controller-status-label">
        <span class="controller-status-dot" aria-hidden="true" />
        <span class="truncate">{{ statusLabel }}</span>
      </span>
    </div>
  </div>
</template>

<style scoped>
.controller-status {
  pointer-events: none;
  font-size: 0.75rem;
  font-weight: 500;
  line-height: 1rem;
  letter-spacing: 0.01em;
}

.controller-status-label {
  display: inline-flex;
  max-width: 100%;
  min-width: 0;
  align-items: center;
  gap: 0.375rem;
}

.controller-status-dot {
  flex: none;
  width: 0.3125rem;
  height: 0.3125rem;
  border-radius: 9999px;
  background-color: currentColor;
}

.controller-status.is-disconnected {
  color: var(--ui-warning);
  animation: controller-status-breathe 2.4s ease-in-out infinite;
}

.controller-status.is-disconnected .controller-status-dot {
  box-shadow: 0 0 8px color-mix(in oklab, currentColor 55%, transparent);
}

.controller-status.is-connected {
  color: var(--ui-success);
}

.controller-status.is-connected .controller-status-dot {
  box-shadow:
    0 0 0 3px color-mix(in oklab, var(--ui-success) 16%, transparent),
    0 0 10px color-mix(in oklab, var(--ui-success) 60%, transparent);
}

@keyframes controller-status-breathe {
  0%,
  100% {
    opacity: 1;
  }

  50% {
    opacity: 0.5;
  }
}

@media (prefers-reduced-motion: reduce) {
  .controller-status.is-disconnected {
    animation: none;
  }
}

.controller-svg {
  /*
   * Derived from the Parchment theme: warm umber body, clay shell, parchment
   * knobs and semantic face-button colours, so the artwork belongs to the
   * same colour system as the rest of the interface.
   */
  --pad-body: color-mix(in oklab, var(--ui-color-neutral-800) 78%, var(--ui-color-primary-600) 22%);
  --pad-shell: color-mix(in oklab, var(--ui-color-neutral-700) 40%, var(--ui-color-primary-600) 60%);
  --pad-well: color-mix(in oklab, var(--ui-color-neutral-900) 85%, var(--ui-color-primary-700) 15%);
  --pad-plus: color-mix(in oklab, var(--ui-color-neutral-700) 70%, var(--ui-color-primary-600) 30%);
  --pad-cap: color-mix(in oklab, var(--ui-color-neutral-300) 70%, var(--ui-color-primary-300) 30%);
  --pad-button: color-mix(in oklab, var(--ui-color-neutral-700) 55%, var(--ui-color-primary-600) 45%);
  --pad-y: var(--ui-warning);
  --pad-x: var(--ui-info);
  --pad-b: var(--ui-error);
  --pad-a: var(--ui-success);
  --pad-ring: var(--ui-color-neutral-100);
  --pad-guide: var(--ui-color-neutral-50);
  --pad-icon: var(--ui-color-neutral-300);
  user-select: none;
  pointer-events: none;
}

.controller-svg * {
  pointer-events: none;
}

.pad-active-from {
  stop-color: var(--ui-primary);
  stop-opacity: 1;
}

.pad-active-to {
  stop-color: var(--ui-primary);
  stop-opacity: 0;
}

/*
 * Only the test page's interactive pads react; the live view stays inert.
 * The descendant selector matters: `pointer-events` is inherited in SVG, and
 * the reset above would otherwise leave the shapes themselves untouchable.
 */
.controller-svg .is-interactive,
.controller-svg .is-interactive * {
  pointer-events: auto;
  cursor: pointer;
  touch-action: none;
}

.is-interactive:focus-visible {
  outline: none;
}

.is-interactive:focus-visible .face-disc,
.is-interactive:focus-visible .mini-disc,
.is-interactive:focus-visible .shoulder-shape,
.is-interactive:focus-visible .trigger-bg,
.is-interactive:focus-visible .dpad-arm,
.is-interactive:focus-visible .stick-well {
  stroke: var(--ui-primary);
  stroke-width: 2;
}

/* ---- shell ------------------------------------------------------------- */

.pad-body {
  fill: var(--pad-body);
}

.pad-shell {
  fill: var(--pad-shell);
}

.shoulder-shape {
  fill: var(--pad-shell);
  transition: fill 0.08s ease;
}

.shoulder.is-on .shoulder-shape {
  fill: url(#pad-active);
}

.guide-logo {
  fill: var(--pad-guide);
}

/* ---- triggers ---------------------------------------------------------- */

.trigger-bg {
  fill: var(--pad-body);
}

.trigger-fill {
  fill: url(#pad-active);
  transition: opacity 0.05s linear;
}

/* ---- analog sticks ----------------------------------------------------- */

.stick.is-interactive,
.stick.is-interactive * {
  cursor: grab;
}

.stick.is-interactive:active,
.stick.is-interactive:active * {
  cursor: grabbing;
}

.stick-hit {
  fill: transparent;
}

.stick-well {
  fill: var(--pad-well);
  transition: stroke 0.08s ease;
}

.stick-cap {
  fill: var(--pad-cap);
  transition: fill 0.08s ease;
}

.stick-ticks {
  fill: var(--pad-ring);
}

/* L3 / R3: pressing the stick lights it up like a face button. */
.stick.is-on .stick-well {
  stroke: var(--ui-primary);
  stroke-width: 2;
  filter: drop-shadow(0 0 6px color-mix(in oklab, var(--ui-primary) 55%, transparent));
}

.stick.is-on .stick-cap {
  fill: url(#pad-active);
}

.stick.is-on .stick-ticks {
  fill: #2a1c14;
}

/* ---- d-pad ------------------------------------------------------------- */

.dpad-plate {
  fill: var(--pad-well);
}

.dpad-outline {
  fill: var(--pad-ring);
}

.dpad-plus {
  fill: var(--pad-plus);
}

.dpad-arm {
  fill: transparent;
  transition: fill 0.06s ease;
}

.dpad-up.is-on .dpad-arm {
  fill: url(#pad-active-up);
}

.dpad-down.is-on .dpad-arm {
  fill: url(#pad-active-down);
}

.dpad-left.is-on .dpad-arm {
  fill: url(#pad-active-left);
}

.dpad-right.is-on .dpad-arm {
  fill: url(#pad-active-right);
}

/* ---- view / menu buttons ----------------------------------------------- */

.mini-disc {
  fill: var(--pad-button);
  transition: fill 0.08s ease;
}

.mini-icon {
  fill: none;
  stroke: var(--pad-icon);
  stroke-width: 2.8;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: stroke 0.08s ease;
}

.mini.is-on .mini-disc {
  fill: url(#pad-active);
}

.mini.is-on .mini-icon {
  stroke: #2a1c14;
}

/* ---- face buttons ------------------------------------------------------ */

.face-disc {
  fill: var(--pad-button);
  transition: fill 0.08s ease;
}

.face-letter {
  font-family: var(--font-sans);
  font-size: 78px;
  font-weight: 800;
  letter-spacing: -0.02em;
  text-anchor: middle;
  dominant-baseline: central;
}

.face-y .face-letter {
  fill: var(--pad-y);
}

.face-x .face-letter {
  fill: var(--pad-x);
}

.face-b .face-letter {
  fill: var(--pad-b);
}

.face-a .face-letter {
  fill: var(--pad-a);
}

.face.is-on .face-disc {
  fill: url(#pad-active);
  filter: drop-shadow(0 0 7px color-mix(in oklab, var(--ui-primary) 58%, transparent));
}

.face.is-on .face-letter {
  fill: #2a1c14;
}
</style>
