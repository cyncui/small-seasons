import Foundation

struct Moment: Equatable {
    var day: Int
    var minute: Int
    var sky: Sky = .clear
    var hour: Double { Double(minute) / 60 }
    var time: String { String(format: "%d:%02d %@", minute / 60 % 12 == 0 ? 12 : minute / 60 % 12,
                              minute % 60, minute < 720 ? "am" : "pm") }
    private static let lengths = [31,28,31,30,31,30,31,31,30,31,30,31]
    private static let months = ["jan","feb","mar","apr","may","jun","jul","aug","sep","oct","nov","dec"]

    static func local(_ date: Date = Date(), zone: TimeZone = .current) -> Moment {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = zone
        let c = calendar.dateComponents([.month,.day,.hour,.minute], from: date)
        let m = c.month! - 1
        return Moment(day: lengths.prefix(m).reduce(0,+) + min(lengths[m], c.day!),
                      minute: c.hour! * 60 + c.minute!)
    }

    var date: String {
        var d = day
        for (i, n) in Self.lengths.enumerated() {
            if d <= n { return "\(Self.months[i]) \(d)" }
            d -= n
        }
        return ""
    }

    var season: Season { Season.all.last { $0.start <= day }! }
    mutating func step(_ direction: Int) {
        let i = Season.all.firstIndex(of: season)!
        day = Season.all[(i + direction + 72) % 72].middle
    }
}

struct Season: Equatable {
    let number: Int
    let start: Int
    let title: String
    var middle: Int { start + (number == 66 ? 1 : 2) }
    static let plates = [11,19,29,39,52,54,59,66].map { n in all.first { $0.number == n }! }

    // Approximate kō boundaries on a fixed year. February 29 shares February 28’s paint.
    static let all = [
        Season(number: 1, start: 35, title: "the east wind thaws ice"),
        Season(number: 2, start: 40, title: "the warbler’s first song"),
        Season(number: 3, start: 45, title: "fish at the thaw"),
        Season(number: 4, start: 50, title: "rain soaks the fields"),
        Season(number: 5, start: 55, title: "mist stays all morning"),
        Season(number: 6, start: 60, title: "new tips on the trees"),
        Season(number: 7, start: 65, title: "insects stir"),
        Season(number: 8, start: 70, title: "peach trees in flower"),
        Season(number: 9, start: 75, title: "butterflies unfold"),
        Season(number: 10, start: 80, title: "sparrows gather twigs"),
        Season(number: 11, start: 85, title: "first cherry blossoms"),
        Season(number: 12, start: 90, title: "thunder in the distance"),
        Season(number: 13, start: 95, title: "swallows overhead"),
        Season(number: 14, start: 100, title: "geese heading north"),
        Season(number: 15, start: 105, title: "a rainbow after rain"),
        Season(number: 16, start: 110, title: "young reeds"),
        Season(number: 17, start: 115, title: "rice shoots after frost"),
        Season(number: 18, start: 120, title: "peonies open"),
        Season(number: 19, start: 125, title: "frogs begin to sing"),
        Season(number: 20, start: 130, title: "earthworms after rain"),
        Season(number: 21, start: 135, title: "tender bamboo"),
        Season(number: 22, start: 141, title: "silkworms wake"),
        Season(number: 23, start: 146, title: "fields of safflower"),
        Season(number: 24, start: 151, title: "the wheat harvest"),
        Season(number: 25, start: 157, title: "young mantises"),
        Season(number: 26, start: 162, title: "fireflies in the grass"),
        Season(number: 27, start: 167, title: "golden plums"),
        Season(number: 28, start: 172, title: "fading self-heal"),
        Season(number: 29, start: 178, title: "irises in bloom"),
        Season(number: 30, start: 183, title: "new crow-dipper shoots"),
        Season(number: 31, start: 188, title: "a breath of warm air"),
        Season(number: 32, start: 193, title: "lotus buds open"),
        Season(number: 33, start: 198, title: "young hawks take wing"),
        Season(number: 34, start: 204, title: "paulownia seeds"),
        Season(number: 35, start: 210, title: "damp summer heat"),
        Season(number: 36, start: 215, title: "a sudden downpour"),
        Season(number: 37, start: 220, title: "a cooler breeze"),
        Season(number: 38, start: 225, title: "cicadas at dusk"),
        Season(number: 39, start: 230, title: "the mist rolls in"),
        Season(number: 40, start: 235, title: "cotton in flower"),
        Season(number: 41, start: 240, title: "the heat recedes"),
        Season(number: 42, start: 245, title: "gold in the rice fields"),
        Season(number: 43, start: 251, title: "dew on the meadow"),
        Season(number: 44, start: 256, title: "the wagtail’s call"),
        Season(number: 45, start: 261, title: "swallows fly south"),
        Season(number: 46, start: 266, title: "the last thunder"),
        Season(number: 47, start: 271, title: "insects retreat"),
        Season(number: 48, start: 276, title: "empty rice paddies"),
        Season(number: 49, start: 281, title: "geese on the horizon"),
        Season(number: 50, start: 286, title: "chrysanthemums open"),
        Season(number: 51, start: 291, title: "crickets on the doorstep"),
        Season(number: 52, start: 296, title: "first frost"),
        Season(number: 53, start: 301, title: "passing drizzle"),
        Season(number: 54, start: 306, title: "maple and ivy turn gold"),
        Season(number: 55, start: 311, title: "winter camellias"),
        Season(number: 56, start: 316, title: "frost in the soil"),
        Season(number: 57, start: 321, title: "the scent of narcissus"),
        Season(number: 58, start: 326, title: "the last rainbow fades"),
        Season(number: 59, start: 331, title: "leaves in the north wind"),
        Season(number: 60, start: 336, title: "golden citrus"),
        Season(number: 61, start: 341, title: "winter settles in"),
        Season(number: 62, start: 346, title: "bears in their dens"),
        Season(number: 63, start: 351, title: "salmon run upstream"),
        Season(number: 64, start: 356, title: "self-heal wakes"),
        Season(number: 65, start: 361, title: "fallen antlers"),
        Season(number: 66, start: 1, title: "wheat stirs beneath snow"),
        Season(number: 67, start: 5, title: "water parsley"),
        Season(number: 68, start: 10, title: "springs run free"),
        Season(number: 69, start: 15, title: "a pheasant calls"),
        Season(number: 70, start: 20, title: "butterbur buds"),
        Season(number: 71, start: 25, title: "ice on the streams"),
        Season(number: 72, start: 30, title: "the first eggs")
    ].sorted { $0.start < $1.start }
}
