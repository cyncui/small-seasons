import Foundation

struct Moment: Equatable {
    var day: Int
    var minute: Int
    var sky: Sky = .clear
    var hour: Double { Double(minute) / 60 }
    var time: String { String(format: "%d:%02d %@", minute / 60 % 12 == 0 ? 12 : minute / 60 % 12,
                              minute % 60, minute < 720 ? "AM" : "PM") }
    private static let lengths = [31,28,31,30,31,30,31,31,30,31,30,31]
    private static let months = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"]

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

    // Approximate kō boundaries on a fixed year. February 29 shares February 28’s paint.
    static let all = [
        Season(number: 1, start: 35, title: "The East Wind Thaws Ice"),
        Season(number: 2, start: 40, title: "The Warbler’s First Song"),
        Season(number: 3, start: 45, title: "Fish at the Thaw"),
        Season(number: 4, start: 50, title: "Rain Soaks the Fields"),
        Season(number: 5, start: 55, title: "Mist Stays All Morning"),
        Season(number: 6, start: 60, title: "New Tips on the Trees"),
        Season(number: 7, start: 65, title: "Insects Stir"),
        Season(number: 8, start: 70, title: "Peach Trees in Flower"),
        Season(number: 9, start: 75, title: "Butterflies Unfold"),
        Season(number: 10, start: 80, title: "Sparrows Gather Twigs"),
        Season(number: 11, start: 85, title: "First Cherry Blossoms"),
        Season(number: 12, start: 90, title: "Thunder in the Distance"),
        Season(number: 13, start: 95, title: "Swallows Overhead"),
        Season(number: 14, start: 100, title: "Geese Heading North"),
        Season(number: 15, start: 105, title: "A Rainbow After Rain"),
        Season(number: 16, start: 110, title: "Young Reeds"),
        Season(number: 17, start: 115, title: "Rice Shoots After Frost"),
        Season(number: 18, start: 120, title: "Peonies Open"),
        Season(number: 19, start: 125, title: "Frogs Begin to Sing"),
        Season(number: 20, start: 130, title: "Earthworms After Rain"),
        Season(number: 21, start: 135, title: "Tender Bamboo"),
        Season(number: 22, start: 141, title: "Silkworms Wake"),
        Season(number: 23, start: 146, title: "Fields of Safflower"),
        Season(number: 24, start: 151, title: "The Wheat Harvest"),
        Season(number: 25, start: 157, title: "Young Mantises"),
        Season(number: 26, start: 162, title: "Fireflies in the Grass"),
        Season(number: 27, start: 167, title: "Golden Plums"),
        Season(number: 28, start: 172, title: "Fading Self-Heal"),
        Season(number: 29, start: 178, title: "Irises in Bloom"),
        Season(number: 30, start: 183, title: "New Crow-Dipper Shoots"),
        Season(number: 31, start: 188, title: "A Breath of Warm Air"),
        Season(number: 32, start: 193, title: "Lotus Buds Open"),
        Season(number: 33, start: 198, title: "Young Hawks Take Wing"),
        Season(number: 34, start: 204, title: "Paulownia Seeds"),
        Season(number: 35, start: 210, title: "Damp Summer Heat"),
        Season(number: 36, start: 215, title: "A Sudden Downpour"),
        Season(number: 37, start: 220, title: "A Cooler Breeze"),
        Season(number: 38, start: 225, title: "Cicadas at Dusk"),
        Season(number: 39, start: 230, title: "The Mist Rolls In"),
        Season(number: 40, start: 235, title: "Cotton in Flower"),
        Season(number: 41, start: 240, title: "The Heat Recedes"),
        Season(number: 42, start: 245, title: "Gold in the Rice Fields"),
        Season(number: 43, start: 251, title: "Dew on the Meadow"),
        Season(number: 44, start: 256, title: "The Wagtail’s Call"),
        Season(number: 45, start: 261, title: "Swallows Fly South"),
        Season(number: 46, start: 266, title: "The Last Thunder"),
        Season(number: 47, start: 271, title: "Insects Retreat"),
        Season(number: 48, start: 276, title: "Empty Rice Paddies"),
        Season(number: 49, start: 281, title: "Geese on the Horizon"),
        Season(number: 50, start: 286, title: "Chrysanthemums Open"),
        Season(number: 51, start: 291, title: "Crickets on the Doorstep"),
        Season(number: 52, start: 296, title: "First Frost"),
        Season(number: 53, start: 301, title: "Passing Drizzle"),
        Season(number: 54, start: 306, title: "Maple and Ivy Turn Gold"),
        Season(number: 55, start: 311, title: "Winter Camellias"),
        Season(number: 56, start: 316, title: "Frost in the Soil"),
        Season(number: 57, start: 321, title: "The Scent of Narcissus"),
        Season(number: 58, start: 326, title: "The Last Rainbow Fades"),
        Season(number: 59, start: 331, title: "Leaves in the North Wind"),
        Season(number: 60, start: 336, title: "Golden Citrus"),
        Season(number: 61, start: 341, title: "Winter Settles In"),
        Season(number: 62, start: 346, title: "Bears in Their Dens"),
        Season(number: 63, start: 351, title: "Salmon Run Upstream"),
        Season(number: 64, start: 356, title: "Self-Heal Wakes"),
        Season(number: 65, start: 361, title: "Fallen Antlers"),
        Season(number: 66, start: 1, title: "Wheat Stirs Beneath Snow"),
        Season(number: 67, start: 5, title: "Water Parsley"),
        Season(number: 68, start: 10, title: "Springs Run Free"),
        Season(number: 69, start: 15, title: "A Pheasant Calls"),
        Season(number: 70, start: 20, title: "Butterbur Buds"),
        Season(number: 71, start: 25, title: "Ice on the Streams"),
        Season(number: 72, start: 30, title: "The First Eggs")
    ].sorted { $0.start < $1.start }
}
